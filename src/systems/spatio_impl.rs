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
                    .upsert(&self.namespace, &id, spatio_point, data, None)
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

    fn point_in_polygon_single(&self, point: GeoPoint<f64>) -> Result<Option<Duration>> {
        // Spatio might not support Point-in-Polygon on stored points natively in the way requested (find points in polygon)
        // Or it might. Let's assume there is a method or return None if unsure.
        // For now, returning None as per "Tier 1" instructions if unsure, but I should try to implement if possible.
        // Assuming search_polygon exists for now.
        /*
        let polygon = // construction
        let (result, duration) = measure_time(|| {
            self.db.search_polygon(&self.namespace, &polygon)
        });
        */
        let _ = point;
        Ok(None)
    }

    fn point_in_polygon_batch(
        &self,
        point: GeoPoint<f64>,
        count: usize,
    ) -> Result<Option<Duration>> {
        let _ = point;
        let _ = count;
        Ok(None)
    }

    fn bbox_query(&self, _center: GeoPoint<f64>, _radius: f64) -> Result<Option<Duration>> {
        Ok(None)
    }

    fn radius_query(&self, _center: GeoPoint<f64>, _radius: f64) -> Result<Option<Duration>> {
        Ok(None)
    }

    fn insert_single(&mut self, point: GeoPoint<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
            let spatio_point = Point3d::new(point.x(), point.y(), 0.0);
            let id = "single_insert";
            let data = serde_json::json!({"data": "test"});
            self.db
                .upsert(&self.namespace, id, spatio_point, data, None)?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
    }

    fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        // id is usize in benchmark, but string in Spatio.
        let id_str = format!("point_{}", id);
        let (result, duration) = measure_time(|| -> Result<()> {
            let _ = self.db.get(&self.namespace, &id_str)?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
    }

    fn delete_by_id(&mut self, id: usize) -> Result<Option<Duration>> {
        let id_str = format!("point_{}", id);
        let (result, duration) = measure_time(|| -> Result<()> {
            let _ = self.db.delete(&self.namespace, &id_str)?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
    }

    fn update_geometry(&mut self, id: usize, new_point: GeoPoint<f64>) -> Result<Option<Duration>> {
        let id_str = format!("point_{}", id);
        let (result, duration) = measure_time(|| -> Result<()> {
            let spatio_point = Point3d::new(new_point.x(), new_point.y(), 0.0);
            let data = serde_json::json!({"data": id_str}); // Preserve data?
            self.db
                .upsert(&self.namespace, &id_str, spatio_point, data, None)?;
            Ok(())
        });
        result?;
        Ok(Some(duration))
    }

    fn cleanup(&mut self) -> Result<()> {
        self.db = Spatio::memory().context("Failed to recreate Spatio database")?;
        Ok(())
    }
}
