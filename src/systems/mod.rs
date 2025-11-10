pub mod spatialite_impl;
pub mod spatio_impl;
pub mod surrealdb_impl;

use crate::data::Dataset;
use anyhow::Result;
use geo_types::{Point, Polygon};
use std::time::Duration;

pub trait GeoSystem {
    fn new() -> Result<Self>
    where
        Self: Sized;

    fn name(&self) -> &str;

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration>;

    fn build_spatial_index(&mut self) -> Result<Duration>;

    fn point_in_polygon_query(&self, polygon: &Polygon<f64>) -> Result<(usize, Duration)>;

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<(usize, Duration)>;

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
