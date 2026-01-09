use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point as GeoPoint;
use spatio::Point3d;
use spatio_client::SpatioClient;
use std::net::SocketAddr;
use std::time::Duration;

pub struct SpatioServerSystem {
    client: SpatioClient,
    namespace: String,
}

use async_trait::async_trait;

#[async_trait]
impl GeoSystem for SpatioServerSystem {
    fn new() -> Result<Self> {
        let client = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let addr: SocketAddr = "127.0.0.1:3000".parse().unwrap();
                SpatioClient::connect(addr)
                    .await
                    .context("Failed to connect to SpatioServer")
            })
        })?;

        Ok(Self {
            client,
            namespace: "bench".to_string(),
        })
    }

    fn name(&self) -> &str {
        "SpatioServer"
    }

    async fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| async {
            for (idx, point) in dataset.points.iter().enumerate() {
                let spatio_point = Point3d::new(point.x(), point.y(), 0.0);
                let id = format!("point_{}", idx);
                let data = serde_json::json!({"data": id});

                self.client
                    .upsert(&self.namespace, &id, spatio_point, data, None)
                    .await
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
            // 1. Define query box (similar to SpatioSystem)
            let r = 0.1;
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

            // 2. Query Bbox
            let candidates = self
                .client
                .query_bbox(&self.namespace, min_x, min_y, max_x, max_y, usize::MAX)
                .await
                .context("Failed to query bbox candidates")?;

            // 3. Filter
            use geo::Contains;
            let mut count = 0;
            for candidate in candidates {
                let p = geo::Point::new(candidate.position.point.x(), candidate.position.point.y());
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
        let (result, duration) = measure_time(|| async {
            for _ in 0..count {
                let r = 0.1;
                let x = point.x();
                let y = point.y();
                let min_x = x - r;
                let min_y = y - r;
                let max_x = x + r;
                let max_y = y + r;

                let _candidates = self
                    .client
                    .query_bbox(&self.namespace, min_x, min_y, max_x, max_y, usize::MAX)
                    .await?;
            }
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn radius_query(&self, center: GeoPoint<f64>, radius: f64) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| async {
            let spatio_center = Point3d::new(center.x(), center.y(), 0.0);
            let results = self
                .client
                .query_radius(&self.namespace, spatio_center, radius, 10_000_000)
                .await
                .context("Failed to execute radius query")?;
            Ok::<usize, anyhow::Error>(results.len())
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
            self.client
                .upsert(&self.namespace, id, spatio_point, data, None)
                .await?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let id_str = format!("point_{}", id);
        let (result, duration) = measure_time(|| async {
            let _ = self.client.get(&self.namespace, &id_str).await?;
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
            let data = serde_json::json!({"data": id_str});
            self.client
                .upsert(&self.namespace, &id_str, spatio_point, data, None)
                .await?;
            Ok::<(), anyhow::Error>(())
        })
        .await;
        result?;
        Ok(Some(duration))
    }

    async fn cleanup(&mut self) -> Result<()> {
        Ok(())
    }
}
