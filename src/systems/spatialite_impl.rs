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

    fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        // WKT Polygon
        let wkt = format!(
            "POLYGON(({} {}, {} {}, {} {}, {} {}))",
            x - buffer,
            y - buffer,
            x + buffer,
            y - buffer,
            x,
            y + buffer,
            x - buffer,
            y - buffer
        );

        let (result, duration) = measure_time(|| -> Result<i64> {
            // Using Spatial Index for efficiency
            // Note: Virtual SpatialIndex interface depends on SpatiaLite version. assuming standard usage.
            // "idx_spatial_points_geom"
            let query = format!(
                "SELECT Count(*) FROM {} 
                 WHERE rowid IN (
                    SELECT rowid FROM SpatialIndex 
                    WHERE f_table_name = '{}' AND search_frame = GeomFromText(?, 4326)
                 ) 
                 AND ST_Contains(GeomFromText(?, 4326), geom)",
                self.table_name, self.table_name
            );

            let count: i64 = self
                .conn
                .query_row(&query, params![wkt, wkt], |row| row.get(0))?;
            Ok(count)
        });
        result?;
        Ok(Some(duration))
    }

    fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        let wkt = format!(
            "POLYGON(({} {}, {} {}, {} {}, {} {}))",
            x - buffer,
            y - buffer,
            x + buffer,
            y - buffer,
            x,
            y + buffer,
            x - buffer,
            y - buffer
        );

        let (result, duration) = measure_time(|| -> Result<Vec<i64>> {
            let mut results = Vec::with_capacity(count);
            let query = format!(
                "SELECT Count(*) FROM {} 
                 WHERE rowid IN (
                    SELECT rowid FROM SpatialIndex 
                    WHERE f_table_name = '{}' AND search_frame = GeomFromText(?, 4326)
                 ) 
                 AND ST_Contains(GeomFromText(?, 4326), geom)",
                self.table_name, self.table_name
            );
            let mut stmt = self.conn.prepare(&query)?;

            for _ in 0..count {
                let c: i64 = stmt.query_row(params![wkt, wkt], |row| row.get(0))?;
                results.push(c);
            }
            Ok(results)
        });
        result?;
        Ok(Some(duration))
    }

    fn bbox_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<i64> {
            // MbrMinX, etc.
            // Using SpatialIndex direct search_frame with BuildMbr
            let query = format!(
                "SELECT Count(*) FROM {} 
                 WHERE rowid IN (
                    SELECT rowid FROM SpatialIndex 
                    WHERE f_table_name = '{}' 
                    AND search_frame = BuildMbr(?, ?, ?, ?, 4326)
                 )",
                self.table_name, self.table_name
            );

            let count: i64 = self.conn.query_row(
                &query,
                params![
                    center.x() - radius,
                    center.y() - radius,
                    center.x() + radius,
                    center.y() + radius
                ],
                |row| row.get(0),
            )?;
            Ok(count)
        });
        result?;
        Ok(Some(duration))
    }

    fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<i64> {
            // For radius query, strictly we should use PtDistWithin which might use index?
            // Or construct Bbox(x-r, y-r, x+r, y+r) on index then Refine with Distance.
            // SpatiaLite's Distance is in degrees for 4326.
            // Assuming radius is in consistent units (here degrees for simplicity as passed from benchmark).
            let query = format!(
                "SELECT Count(*) FROM {} 
                 WHERE rowid IN (
                    SELECT rowid FROM SpatialIndex 
                    WHERE f_table_name = '{}' 
                    AND search_frame = BuildMbr(?, ?, ?, ?, 4326)
                 )
                 AND ST_Distance(geom, MakePoint(?, ?, 4326)) < ?",
                self.table_name, self.table_name
            );
            let r = radius; // Assuming degrees
            let count: i64 = self.conn.query_row(
                &query,
                params![
                    center.x() - r,
                    center.y() - r,
                    center.x() + r,
                    center.y() + r, // bbox
                    center.x(),
                    center.y(),
                    r // distance check
                ],
                |row| row.get(0),
            )?;
            Ok(count)
        });
        result?;
        Ok(Some(duration))
    }

    fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            let id = 999999999;
            self.conn.execute(
                &format!(
                    "INSERT INTO {} (id, lon, lat, data, geom) VALUES (?1, ?2, ?3, ?4, MakePoint(?2, ?3, 4326))",
                    self.table_name
                ),
                params![id, point.x(), point.y(), "single_insert"],
            )?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
    }

    fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            let _: i32 = self.conn.query_row(
                &format!("SELECT 1 FROM {} WHERE id = ?1", self.table_name),
                params![id],
                |row| row.get(0),
            )?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
    }

    fn delete_by_id(&mut self, id: usize) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            self.conn.execute(
                &format!("DELETE FROM {} WHERE id = ?1", self.table_name),
                params![id],
            )?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
    }

    fn update_geometry(&mut self, id: usize, new_point: Point<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            self.conn.execute(
                 &format!("UPDATE {} SET geom = MakePoint(?2, ?3, 4326), lon = ?2, lat = ?3 WHERE id = ?1", self.table_name),
                 params![id, new_point.x(), new_point.y()],
             )?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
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
