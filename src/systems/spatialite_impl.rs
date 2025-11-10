use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{anyhow, Context, Result};
use geo_types::{Point, Polygon};
use rusqlite::{params, Connection};
use std::time::Duration;

pub struct SpatiaLiteSystem {
    conn: Connection,
    table_name: String,
}

impl GeoSystem for SpatiaLiteSystem {
    fn new() -> Result<Self> {
        let conn =
            Connection::open_in_memory().context("Failed to create in-memory SQLite database")?;

        // Load SpatiaLite extension - REQUIRED
        let extension_paths = vec![
            "mod_spatialite",
            "/opt/homebrew/opt/libspatialite/lib/mod_spatialite",
            "/usr/lib/x86_64-linux-gnu/mod_spatialite",
            "/usr/local/lib/mod_spatialite",
            "/usr/lib/mod_spatialite",
            "/opt/homebrew/lib/mod_spatialite",
        ];

        let mut last_error = None;
        let mut loaded = false;

        unsafe {
            conn.load_extension_enable()
                .context("Failed to enable extension loading")?;

            for path in &extension_paths {
                match conn.load_extension(path, None) {
                    Ok(_) => {
                        eprintln!("✓ Successfully loaded SpatiaLite extension from: {}", path);
                        loaded = true;
                        break;
                    }
                    Err(e) => {
                        last_error = Some(e);
                    }
                }
            }

            conn.load_extension_disable()
                .context("Failed to disable extension loading")?;
        }

        if !loaded {
            let error_msg = "Failed to load SpatiaLite extension from any known path";
            return Err(anyhow!(error_msg));
        }

        // Verify SpatiaLite functions are available by testing InitSpatialMetadata
        conn.query_row("SELECT InitSpatialMetadata(1)", [], |_| Ok(()))
            .context(
                "Failed to initialize SpatiaLite metadata.\n\
                 The extension loaded but InitSpatialMetadata is not available.\n\
                 This may indicate an incomplete SpatiaLite installation.",
            )?;

        // Create table with geometry column
        conn.execute(
            "CREATE TABLE IF NOT EXISTS spatial_points (
                id INTEGER PRIMARY KEY,
                lon REAL NOT NULL,
                lat REAL NOT NULL,
                data TEXT
            )",
            [],
        )
        .context("Failed to create spatial_points table")?;

        conn.query_row(
            "SELECT AddGeometryColumn('spatial_points', 'geom', 4326, 'POINT', 'XY')",
            [],
            |_| Ok(()),
        )
        .context("Failed to add geometry column")?;

        Ok(Self {
            conn,
            table_name: "spatial_points".to_string(),
        })
    }

    fn name(&self) -> &str {
        "SpatiaLite"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            for (idx, point) in dataset.points.iter().enumerate() {
                let data = format!("point_{}", idx);
                self.conn
                    .execute(
                        &format!(
                            "INSERT INTO {} (id, lon, lat, data, geom) VALUES (?1, ?2, ?3, ?4, MakePoint(?2, ?3, 4326))",
                            self.table_name
                        ),
                        params![idx as i64, point.x(), point.y(), data],
                    )
                    .context(format!("Failed to insert point {}", idx))?;
            }

            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            self.conn
                .query_row(
                    &format!("SELECT CreateSpatialIndex('{}', 'geom')", self.table_name),
                    [],
                    |_| Ok(()),
                )
                .context("Failed to create spatial index")?;

            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn point_in_polygon_query(&self, polygon: &Polygon<f64>) -> Result<(usize, Duration)> {
        let (result, duration) = measure_time(|| -> Result<usize> {
            let exterior = polygon.exterior();
            let coords: Vec<geo_types::Coord<f64>> = exterior.coords().cloned().collect();

            if coords.is_empty() {
                return Ok(0);
            }

            // Use native SpatiaLite ST_Contains
            let coords_wkt: Vec<String> =
                coords.iter().map(|c| format!("{} {}", c.x, c.y)).collect();
            let polygon_wkt = format!("POLYGON(({}))", coords_wkt.join(", "));

            let query = format!(
                "SELECT COUNT(*) FROM {} WHERE ST_Contains(GeomFromText(?1, 4326), geom)",
                self.table_name
            );

            let count: i64 = self
                .conn
                .query_row(&query, params![polygon_wkt], |row| row.get(0))
                .context("Failed to execute ST_Contains query")?;

            Ok(count as usize)
        });

        let count = result?;
        Ok((count, duration))
    }

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<(usize, Duration)> {
        let (result, duration) = measure_time(|| -> Result<usize> {
            let mut count = 0;

            for (p1, p2) in point_pairs {
                // Use native SpatiaLite Distance function
                let query = "SELECT Distance(MakePoint(?1, ?2, 4326), MakePoint(?3, ?4, 4326), 1)";

                let _distance: f64 = self
                    .conn
                    .query_row(query, params![p1.x(), p1.y(), p2.x(), p2.y()], |row| {
                        row.get(0)
                    })
                    .context("Failed to calculate distance")?;

                count += 1;
            }

            Ok(count)
        });

        let count = result?;
        Ok((count, duration))
    }

    fn cleanup(&mut self) -> Result<()> {
        // Remove entries from SpatiaLite metadata tables manually
        // This is necessary because DROP TABLE doesn't clean up geometry_columns
        self.conn
            .execute(
                "DELETE FROM geometry_columns WHERE f_table_name = ?1",
                params![self.table_name],
            )
            .ok(); // Ignore errors if entry doesn't exist

        // Drop the spatial index table if it exists
        self.conn
            .execute(
                &format!("DROP TABLE IF EXISTS idx_{}_geom", self.table_name),
                [],
            )
            .ok();

        // Drop the main table
        self.conn
            .execute(&format!("DROP TABLE IF EXISTS {}", self.table_name), [])
            .context("Failed to drop table")?;

        // Recreate the table
        self.conn
            .execute(
                "CREATE TABLE spatial_points (
                    id INTEGER PRIMARY KEY,
                    lon REAL NOT NULL,
                    lat REAL NOT NULL,
                    data TEXT
                )",
                [],
            )
            .context("Failed to recreate table")?;

        // Re-add the geometry column
        self.conn
            .query_row(
                "SELECT AddGeometryColumn('spatial_points', 'geom', 4326, 'POINT', 'XY')",
                [],
                |_| Ok(()),
            )
            .context("Failed to re-add geometry column after cleanup")?;

        Ok(())
    }
}
