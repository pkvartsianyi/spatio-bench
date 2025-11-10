use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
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
        unsafe {
            conn.load_extension_enable()
                .context("Failed to enable extension loading")?;

            conn.load_extension("mod_spatialite", None)
                .or_else(|_| {
                    conn.load_extension("/opt/homebrew/opt/libspatialite/lib/mod_spatialite", None)
                })
                .or_else(|_| conn.load_extension("/usr/lib/x86_64-linux-gnu/mod_spatialite", None))
                .or_else(|_| conn.load_extension("/usr/local/lib/mod_spatialite", None))
                .context(
                    "Failed to load SpatiaLite extension.\n\
                     Please install SpatiaLite:\n\
                     - macOS: brew install libspatialite\n\
                     - Linux (Debian/Ubuntu): apt-get install libspatialite7\n\
                     - Linux (Fedora/RHEL): dnf install libspatialite",
                )?;

            conn.load_extension_disable()
                .context("Failed to disable extension loading")?;
        }

        // Initialize SpatiaLite metadata
        conn.execute("SELECT InitSpatialMetadata(1)", [])
            .context("Failed to initialize SpatiaLite metadata")?;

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

        conn.execute(
            "SELECT AddGeometryColumn('spatial_points', 'geom', 4326, 'POINT', 'XY')",
            [],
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
                .execute(
                    &format!("SELECT CreateSpatialIndex('{}', 'geom')", self.table_name),
                    [],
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
        self.conn
            .execute(&format!("DROP TABLE IF EXISTS {}", self.table_name), [])
            .context("Failed to drop table")?;

        self.conn
            .execute(
                "CREATE TABLE IF NOT EXISTS spatial_points (
                    id INTEGER PRIMARY KEY,
                    lon REAL NOT NULL,
                    lat REAL NOT NULL,
                    data TEXT
                )",
                [],
            )
            .context("Failed to recreate table")?;

        Ok(())
    }
}
