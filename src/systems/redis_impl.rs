use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point;
use std::time::Duration;

pub struct RedisSystem {
    #[allow(dead_code)]
    client: redis::Client,
    conn: Option<redis::aio::MultiplexedConnection>,
    key: String,
}

use async_trait::async_trait;

#[async_trait]
impl GeoSystem for RedisSystem {
    fn new() -> Result<Self> {
        let client = redis::Client::open("redis://127.0.0.1:6379/?response_timeout=30")
            .context("Failed to create Redis client")?;

        let conn = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async { client.get_multiplexed_async_connection().await })
        })
        .context("Failed to connect to Redis")?;

        Ok(Self {
            client,
            conn: Some(conn),
            key: "spatial_points".to_string(),
        })
    }

    fn name(&self) -> &str {
        "Redis"
    }

    async fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let mut conn = self.conn.clone().context("No connection")?;

        let (result, duration) = measure_time(|| async {
            let mut pipeline = redis::pipe();
            pipeline.atomic();

            for (idx, point) in dataset.points.iter().enumerate() {
                // Use HSET for RediSearch compatibility
                // Key: spatial_points:{id}
                // Field: location
                // Value: "lon,lat" string format for GEO field
                let key = format!("{}:{}", self.key, idx);
                let location = format!("{},{}", point.x(), point.y());

                pipeline
                    .cmd("HSET")
                    .arg(&key)
                    .arg("location")
                    .arg(location)
                    .ignore();

                if (idx + 1) % 1000 == 0 {
                    pipeline.query_async::<()>(&mut conn).await?;
                    pipeline = redis::pipe();
                    pipeline.atomic();
                }
            }
            if pipeline.len() > 0 {
                pipeline.query_async::<()>(&mut conn).await?;
            }

            // Create Index immediately after ingestion so queries work
            let _: () = redis::cmd("FT.CREATE")
                .arg("productidx")
                .arg("ON")
                .arg("HASH")
                .arg("PREFIX")
                .arg("1")
                .arg(format!("{}:", self.key))
                .arg("SCHEMA")
                .arg("location")
                .arg("GEO")
                .query_async(&mut conn)
                .await
                .or_else(|err| {
                    // Ignore "Index already exists" error
                    if err.to_string().contains("already exists") {
                        Ok(())
                    } else {
                        Err(err)
                    }
                })?;

            Ok::<(), anyhow::Error>(())
        })
        .await;

        result?;
        Ok(duration)
    }

    async fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        let _ = point;
        Ok(None)
    }

    async fn point_in_polygon_batch(
        &self,
        point: Point<f64>,
        count: usize,
    ) -> Result<Option<Duration>> {
        let _ = point;
        let _ = count;
        Ok(None)
    }

    async fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| async {
            // FT.SEARCH productidx '@location:[lon lat radius unit]'
            // Example: FT.SEARCH productidx '@location:[-104.8 38.8 100 mi]'
            // We use km or m.
            let query = format!("@location:[{} {} {} m]", center.x(), center.y(), radius);

            let result: redis::Value = redis::cmd("FT.SEARCH")
                .arg("productidx")
                .arg(query)
                .arg("LIMIT")
                .arg("0")
                .arg("0") // We just want count
                .query_async(&mut conn)
                .await?;

            // Response is [total_results, ...keys...]
            // With LIMIT 0 0, it should be [total_results]
            let count = match result {
                // Redis crate > 0.24 uses Array for multi-bulk
                redis::Value::Array(items) => {
                    if let Some(redis::Value::Int(c)) = items.first() {
                        *c as usize
                    } else {
                        0
                    }
                }
                _ => 0,
            };
            Ok::<usize, anyhow::Error>(count)
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| async {
            let id = "single_insert";
            let key = format!("{}:{}", self.key, id);
            let location = format!("{},{}", point.x(), point.y());
            let _: () = redis::cmd("HSET")
                .arg(&key)
                .arg("location")
                .arg(location)
                .query_async(&mut conn)
                .await?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| async {
            let key = format!("{}:{}", self.key, id);
            let _: redis::Value = redis::cmd("HGETALL")
                .arg(&key)
                .query_async(&mut conn)
                .await?;
            Ok::<(), anyhow::Error>(())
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
        let mut conn = self.conn.clone().context("No connection")?;
        let (result, duration) = measure_time(|| async {
            let key = format!("{}:{}", self.key, id);
            let location = format!("{},{}", new_point.x(), new_point.y());
            let _: () = redis::cmd("HSET")
                .arg(&key)
                .arg("location")
                .arg(location)
                .query_async(&mut conn)
                .await?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn cleanup(&mut self) -> Result<()> {
        let mut conn = self.conn.clone().context("No connection")?;

        // Drop index
        let _ = redis::cmd("FT.DROPINDEX")
            .arg("productidx")
            .query_async::<()>(&mut conn)
            .await; // Ignore error if not exists

        // Flush DB
        let _: () = redis::cmd("FLUSHDB").query_async(&mut conn).await?;
        Ok(())
    }
}
