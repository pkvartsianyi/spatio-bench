use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point as GeoPoint;
use spatio::compute::spatial::algorithms::{distance_between, DistanceMetric};
use spatio::{Point, Point3d, Spatio};
use std::time::Duration;

pub struct SpatioSystem {
    db: Spatio,
    namespace: String,
}

impl GeoSystem for SpatioSystem {
    fn new() -> Result<Self> {
        let db = Spatio::memory().context("Failed to create Spatio in-memory database")?;
        Ok(Self {
            db,
            namespace: "bench".to_string(),
        })
    }

    fn name(&self) -> &str {
        "Spatio"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            for (idx, point) in dataset.points.iter().enumerate() {
                let spatio_point = Point3d::new(point.x(), point.y(), 0.0);
                let id = format!("point_{}", idx);
                let data = serde_json::json!({"data": id});
                self.db
                    .update_location(&self.namespace, &id, spatio_point, data)
                    .context(format!("Failed to insert point {}", idx))?;
            }
            Ok(())
        });
        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
        let duration = measure_time(|| {}).1;
        Ok(duration)
    }

    fn distance_calculation(
        &self,
        point_pairs: &[(GeoPoint<f64>, GeoPoint<f64>)],
    ) -> Result<Option<(usize, Duration)>> {
        let (result, duration) = measure_time(|| -> Result<usize> {
            let mut count = 0;
            for (p1, p2) in point_pairs {
                let spatio_p1 = Point::new(p1.x(), p1.y());
                let spatio_p2 = Point::new(p2.x(), p2.y());
                let _distance = distance_between(&spatio_p1, &spatio_p2, DistanceMetric::Haversine);
                count += 1;
            }
            Ok(count)
        });
        let count = result?;
        Ok(Some((count, duration)))
    }

    fn cleanup(&mut self) -> Result<()> {
        self.db = Spatio::memory().context("Failed to recreate Spatio database")?;
        Ok(())
    }
}
