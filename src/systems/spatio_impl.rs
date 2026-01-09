use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point as GeoPoint;
use spatio::{Point3d, Spatio};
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
            // "Implement using contains" approach:
            // 1. Create a polygon around the point (simulating a query region).

            // Construct a query polygon (box) around the target point
            let r = 0.1; // roughly 11km box
            let x = point.x();
            let y = point.y();
            let min_x = x - r;
            let min_y = y - r;
            let max_x = x + r;
            let max_y = y + r;

            let polygon = geo::Polygon::new(
                geo::LineString::from(vec![
                    (min_x, min_y),
                    (max_x, min_y),
                    (max_x, max_y),
                    (min_x, max_y),
                    (min_x, min_y),
                ]),
                vec![],
            );

            // 2. Optimization: First query using BBox of the polygon to narrow down candidates from Spatio.
            let candidates = self
                .db
                .query_bbox(&self.namespace, min_x, min_y, max_x, max_y, usize::MAX)
                .context("Failed to query bbox candidates")?;

            // 3. Filter candidates using rigorous `contains` check.
            use geo::Contains;
            let mut count = 0;
            for candidate in candidates {
                let p = geo::Point::new(candidate.position.x(), candidate.position.y());
                if polygon.contains(&p) {
                    count += 1;
                }
            }

            Ok::<bool, anyhow::Error>(count > 0)
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn point_in_polygon_batch(
        &self,
        point: GeoPoint<f64>,
        count: usize,
    ) -> Result<Option<Duration>> {
        let _ = point;
        let _ = count;
        Ok(None)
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
