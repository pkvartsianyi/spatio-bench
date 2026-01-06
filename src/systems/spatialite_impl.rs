use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{anyhow, Context, Result};
use geo_types::Point;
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

        let extension_paths = vec![
            "mod_spatialite",
            "/opt/homebrew/opt/libspatialite/lib/mod_spatialite",
            "/usr/lib/x86_64-linux-gnu/mod_spatialite",
            "/usr/local/lib/mod_spatialite",
            "/usr/lib/mod_spatialite",
            "/opt/homebrew/lib/mod_spatialite",
        ];

        let mut loaded = false;

        unsafe {
            conn.load_extension_enable()
                .context("Failed to enable extension loading")?;

            for path in &extension_paths {
                match conn.load_extension(path, None::<&str>) {
                    Ok(_) => {
                        loaded = true;
                        break;
                    }
                    Err(_) => {}
                }
            }

            conn.load_extension_disable()
                .context("Failed to disable extension loading")?;
        }

        if !loaded {
            return Err(anyhow!("Failed to load SpatiaLite extension"));
        }

        conn.query_row("SELECT InitSpatialMetadata(1)", [], |_| Ok(()))
            .context("Failed to initialize SpatiaLite metadata")?;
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
                    )?;
            }
            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            self.conn.query_row(
                &format!("SELECT CreateSpatialIndex('{}', 'geom')", self.table_name),
                [],
                |_| Ok(()),
            )?;
            Ok(())
        });

        result?;
        Ok(duration)
    }

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<Option<(usize, Duration)>> {
        let (result, duration) = measure_time(|| -> Result<usize> {
            let mut count = 0;
            for (p1, p2) in point_pairs {
                let query = "SELECT Distance(MakePoint(?1, ?2, 4326), MakePoint(?3, ?4, 4326), 1)";
                let _distance: f64 =
                    self.conn
                        .query_row(query, params![p1.x(), p1.y(), p2.x(), p2.y()], |row| {
                            row.get(0)
                        })?;
                count += 1;
            }
            Ok(count)
        });

        let count = result?;
        Ok(Some((count, duration)))
    }

    fn cleanup(&mut self) -> Result<()> {
        self.conn
            .execute(
                "DELETE FROM geometry_columns WHERE f_table_name = ?1",
                params![self.table_name],
            )
            .ok();
        self.conn
            .execute(
                &format!("DROP TABLE IF EXISTS idx_{}_geom", self.table_name),
                [],
            )
            .ok();
        self.conn
            .execute(&format!("DROP TABLE IF EXISTS {}", self.table_name), [])?;
        self.conn.execute(
            "CREATE TABLE spatial_points (
                    id INTEGER PRIMARY KEY,
                    lon REAL NOT NULL,
                    lat REAL NOT NULL,
                    data TEXT
                )",
            [],
        )?;
        self.conn.query_row(
            "SELECT AddGeometryColumn('spatial_points', 'geom', 4326, 'POINT', 'XY')",
            [],
            |_| Ok(()),
        )?;
        Ok(())
    }
}
