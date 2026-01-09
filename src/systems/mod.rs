pub mod postgis_impl;
pub mod redis_impl;
pub mod spatialite_impl;
pub mod spatio_impl;
pub mod spatio_server_impl;
pub mod surrealdb_impl;

use crate::data::Dataset;
use anyhow::Result;
use geo_types::Point;
use std::time::Duration;

#[async_trait::async_trait]
pub trait GeoSystem: Send + Sync {
    fn new() -> Result<Self>
    where
        Self: Sized;

    fn name(&self) -> &str;

    async fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration>;

    // Tier 1 - Universal Spatial Core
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
        let _ = center;
        let _ = radius;
        Ok(None)
    }

    async fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let _ = point;
        Ok(None)
    }

    async fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let _ = id;
        Ok(None)
    }

    // Tier 3 - Optional
    async fn update_geometry(
        &mut self,
        id: usize,
        new_point: Point<f64>,
    ) -> Result<Option<Duration>> {
        let _ = id;
        let _ = new_point;
        Ok(None)
    }

    async fn cleanup(&mut self) -> Result<()>;
}

pub async fn measure_time<F, Fut, T>(f: F) -> (T, Duration)
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = T>,
{
    let start = std::time::Instant::now();
    let result = f().await;
    let duration = start.elapsed();
    (result, duration)
}
