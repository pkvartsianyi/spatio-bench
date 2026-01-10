use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point as GeoPoint;
use spatio::{Point3d, Polygon, Spatio};
use std::time::Duration;

pub struct SpatioSystem {
    db: Spatio,
    namespace: String,
}

use async_trait::async_trait;

#[async_trait]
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

    async fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| async {
            for (idx, point) in dataset.points.iter().enumerate() {
                let spatio_point = Point3d::new(point.x(), point.y(), 0.0);
                let id = format!("point_{}", idx);
                let data = serde_json::json!({"data": id});
                self.db
                    .upsert(&self.namespace, &id, spatio_point, data, None)
                    .context(format!("Failed to insert point {}", idx))?;
            }
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(duration)
    }

    async fn point_in_polygon_single(&self, point: GeoPoint<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| async {
            let r = 0.1;
            let x = point.x();
            let y = point.y();
            let exterior = geo::LineString::from(vec![
                (x - r, y - r),
                (x + r, y - r),
                (x + r, y + r),
                (x - r, y + r),
                (x - r, y - r),
            ]);
            let polygon = Polygon::new(exterior, vec![]);

            let results = self
                .db
                .query_polygon(&self.namespace, &polygon, usize::MAX)
                .context("Failed to query polygon")?;

            Ok::<bool, anyhow::Error>(!results.is_empty())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn radius_query(&self, center: GeoPoint<f64>, radius: f64) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| async {
            let spatio_center = spatio::Point3d::new(center.x(), center.y(), 0.0);
            let count = self
                .db
                .query_radius(&self.namespace, &spatio_center, radius, 10_000_000)
                .map(|results| results.len())
                .context("Failed to execute radius query")?;
            Ok::<usize, anyhow::Error>(count)
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn insert_single(&mut self, point: GeoPoint<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| async {
            let spatio_point = Point3d::new(point.x(), point.y(), 0.0);
            let id = "single_insert";
            let data = serde_json::json!({"data": "test"});
            self.db
                .upsert(&self.namespace, id, spatio_point, data, None)?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        // id is usize in benchmark, but string in Spatio.
        let id_str = format!("point_{}", id);
        let (result, duration) = measure_time(|| async {
            let _ = self.db.get(&self.namespace, &id_str)?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn update_geometry(
        &mut self,
        id: usize,
        new_point: GeoPoint<f64>,
    ) -> Result<Option<Duration>> {
        let id_str = format!("point_{}", id);
        let (result, duration) = measure_time(|| async {
            let spatio_point = Point3d::new(new_point.x(), new_point.y(), 0.0);
            let data = serde_json::json!({"data": id_str}); // Preserve data?
            self.db
                .upsert(&self.namespace, &id_str, spatio_point, data, None)?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn cleanup(&mut self) -> Result<()> {
        self.db = Spatio::memory().context("Failed to recreate Spatio database")?;
        Ok(())
    }
}
