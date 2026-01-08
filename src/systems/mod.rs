pub mod postgis_impl;
pub mod redis_impl;
pub mod spatialite_impl;
pub mod spatio_impl;
pub mod surrealdb_impl;
pub mod tile38_impl;

use crate::data::Dataset;
use anyhow::Result;
use geo_types::Point;
use std::time::Duration;

pub trait GeoSystem {
    fn new() -> Result<Self>
    where
        Self: Sized;

    fn name(&self) -> &str;

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration>;

    fn build_spatial_index(&mut self) -> Result<Duration>;

    // Tier 1 - Universal Spatial Core
    fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        let _ = point;
        Ok(None)
    }

    fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let _ = point;
        let _ = count;
        Ok(None)
    }

    fn bbox_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let _ = center;
        let _ = radius;
        Ok(None)
    }

    fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let _ = center;
        let _ = radius;
        Ok(None)
    }

    fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let _ = point;
        Ok(None)
    }

    fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let _ = id;
        Ok(None)
    }

    fn delete_by_id(&mut self, id: usize) -> Result<Option<Duration>> {
        let _ = id;
        Ok(None)
    }

    // Tier 3 - Optional
    fn update_geometry(&mut self, id: usize, new_point: Point<f64>) -> Result<Option<Duration>> {
        let _ = id;
        let _ = new_point;
        Ok(None)
    }

    fn cleanup(&mut self) -> Result<()>;
}

pub fn measure_time<F, T>(f: F) -> (T, Duration)
where
    F: FnOnce() -> T,
{
    let start = std::time::Instant::now();
    let result = f();
    let duration = start.elapsed();
    (result, duration)
}
