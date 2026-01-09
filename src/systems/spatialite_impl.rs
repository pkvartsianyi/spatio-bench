use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{anyhow, Context, Result};
use geo_types::Point;
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::spawn_blocking;

pub struct SpatiaLiteSystem {
    conn: Arc<Mutex<Connection>>,
    table_name: String,
}

use async_trait::async_trait;

#[async_trait]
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
            conn: Arc::new(Mutex::new(conn)),
            table_name: "spatial_points".to_string(),
        })
    }

    fn name(&self) -> &str {
        "SpatiaLite"
    }

    async fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let conn = self.conn.clone();
        let points = dataset.points.clone(); // Dataset needs to be cloned or moved? Dataset is &Dataset. Points is Vec<Point>. Clone needed for move.
                                             // Wait, dataset is large. Cloning points is expensive.
                                             // But we are benchmarking ingestion. Cloning overhead?
                                             // ingesting 50k points takes time. Cloning 50k points takes <1ms.
                                             // But if `dataset` Ref is passed, we can't move it into spawn_blocking (requires 'static or owned).
                                             // So we MUST clone.
        let table_name = self.table_name.clone();

        let (result, duration) = measure_time(|| async move {
             spawn_blocking(move || {
                let mut conn = conn.lock().unwrap();
                let tx = conn.transaction()?;
                for (idx, point) in points.iter().enumerate() {
                    let data = format!("point_{}", idx);
                    tx.execute(
                            &format!(
                                "INSERT INTO {} (id, lon, lat, data, geom) VALUES (?1, ?2, ?3, ?4, MakePoint(?2, ?3, 4326))",
                                table_name
                            ),
                            params![idx as i64, point.x(), point.y(), data],
                        )?;
                }
                tx.commit()?;
                Ok::<(), anyhow::Error>(())
            }).await?
        }).await;

        result?;
        Ok(duration)
    }

    async fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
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

        let table_name = self.table_name.clone();
        let conn = self.conn.clone();

        // Using Spatial Index for efficiency
        let query = format!(
            "SELECT Count(*) FROM {} 
             WHERE rowid IN (
                SELECT rowid FROM SpatialIndex 
                WHERE f_table_name = '{}' AND search_frame = GeomFromText(?, 4326)
             ) 
             AND ST_Contains(GeomFromText(?, 4326), geom)",
            table_name, table_name
        );

        let (result, duration) = measure_time(|| async move {
            spawn_blocking(move || {
                let conn = conn.lock().unwrap();
                let count: i64 = conn.query_row(&query, params![wkt, wkt], |row| row.get(0))?;
                Ok::<i64, anyhow::Error>(count)
            })
            .await?
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn point_in_polygon_batch(
        &self,
        point: Point<f64>,
        count: usize,
    ) -> Result<Option<Duration>> {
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

        let table_name = self.table_name.clone();
        let conn = self.conn.clone();

        let query = format!(
            "SELECT Count(*) FROM {} 
             WHERE rowid IN (
                SELECT rowid FROM SpatialIndex 
                WHERE f_table_name = '{}' AND search_frame = GeomFromText(?, 4326)
             ) 
             AND ST_Contains(GeomFromText(?, 4326), geom)",
            table_name, table_name
        );

        let (result, duration) = measure_time(|| async move {
            spawn_blocking(move || {
                let conn = conn.lock().unwrap();
                let mut stmt = conn.prepare(&query)?;
                let mut results = Vec::with_capacity(count);
                for _ in 0..count {
                    let c: i64 = stmt.query_row(params![wkt, wkt], |row| row.get(0))?;
                    results.push(c);
                }
                Ok::<Vec<i64>, anyhow::Error>(results)
            })
            .await?
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let table_name = self.table_name.clone();
        let conn = self.conn.clone();

        let query = format!(
            "SELECT Count(*) FROM {} 
             WHERE rowid IN (
                SELECT rowid FROM SpatialIndex 
                WHERE f_table_name = '{}' 
                AND search_frame = BuildMbr(?, ?, ?, ?, 4326)
             )
             AND ST_Distance(geom, MakePoint(?, ?, 4326), 1) < ?",
            table_name, table_name
        );
        let r_deg = radius / 111_320.0;
        let min_x = center.x() - r_deg;
        let min_y = center.y() - r_deg;
        let max_x = center.x() + r_deg;
        let max_y = center.y() + r_deg;

        let (result, duration) = measure_time(|| async move {
            spawn_blocking(move || {
                let conn = conn.lock().unwrap();
                let count: i64 = conn.query_row(
                    &query,
                    params![min_x, min_y, max_x, max_y, center.x(), center.y(), radius],
                    |row| row.get(0),
                )?;
                Ok::<i64, anyhow::Error>(count)
            })
            .await?
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let table_name = self.table_name.clone();
        let conn = self.conn.clone();

        let id = 999999999;
        let query = format!(
            "INSERT INTO {} (id, lon, lat, data, geom) VALUES (?1, ?2, ?3, ?4, MakePoint(?2, ?3, 4326))",
            table_name
        );
        let (result, duration) = measure_time(|| async move {
            spawn_blocking(move || {
                let conn = conn.lock().unwrap();
                conn.execute(&query, params![id, point.x(), point.y(), "single_insert"])?;
                Ok::<(), anyhow::Error>(())
            })
            .await?
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let table_name = self.table_name.clone();
        let conn = self.conn.clone();

        let query = format!("SELECT 1 FROM {} WHERE id = ?1", table_name);
        // id is usize, Copy.
        let (result, duration) = measure_time(|| async move {
            spawn_blocking(move || {
                let conn = conn.lock().unwrap();
                let _: i32 = conn.query_row(&query, params![id], |row| row.get(0))?;
                Ok::<(), anyhow::Error>(())
            })
            .await?
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn update_geometry(
        &mut self,
        id: usize,
        new_point: Point<f64>,
    ) -> Result<Option<Duration>> {
        let table_name = self.table_name.clone();
        let conn = self.conn.clone();

        let query = format!(
            "UPDATE {} SET geom = MakePoint(?2, ?3, 4326), lon = ?2, lat = ?3 WHERE id = ?1",
            table_name
        );
        let (result, duration) = measure_time(|| async move {
            spawn_blocking(move || {
                let conn = conn.lock().unwrap();
                conn.execute(&query, params![id, new_point.x(), new_point.y()])?;
                Ok::<(), anyhow::Error>(())
            })
            .await?
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn cleanup(&mut self) -> Result<()> {
        let conn_arc = self.conn.clone();
        let table_name = self.table_name.clone(); // table_name is String

        spawn_blocking(move || {
            let conn = conn_arc.lock().unwrap();
            conn.execute(
                "DELETE FROM geometry_columns WHERE f_table_name = ?1",
                params![table_name],
            )
            .ok();
            conn.execute(&format!("DROP TABLE IF EXISTS idx_{}_geom", table_name), [])
                .ok();
            conn.execute(&format!("DROP TABLE IF EXISTS {}", table_name), [])?;
            conn.execute(
                "CREATE TABLE spatial_points (
                        id INTEGER PRIMARY KEY,
                        lon REAL NOT NULL,
                        lat REAL NOT NULL,
                        data TEXT
                    )",
                [],
            )?;
            conn.query_row(
                "SELECT AddGeometryColumn('spatial_points', 'geom', 4326, 'POINT', 'XY')",
                [],
                |_| Ok(()),
            )?;
            Ok::<(), anyhow::Error>(())
        })
        .await??;
        Ok(())
    }
}
