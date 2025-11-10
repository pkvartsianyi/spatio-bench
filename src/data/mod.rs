
pub mod generator;
pub mod types;

pub use generator::DatasetGenerator;
pub use types::*;

use anyhow::Result;
use geo_types::{LineString, Point, Polygon};
use geojson::{Feature, FeatureCollection, Geometry, Value};
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct DatasetConfig {
    pub size: usize,
    pub bounds: (f64, f64, f64, f64),
    pub distribution: DistributionType,
    pub seed: Option<u64>,
}

impl Default for DatasetConfig {
    fn default() -> Self {
        Self {
            size: 10_000,
            bounds: (-125.0, 25.0, -65.0, 50.0),
            distribution: DistributionType::Uniform,
            seed: Some(42),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum DistributionType {
    Uniform,
    Clustered,
    Grid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    pub points: Vec<Point<f64>>,
    pub polygons: Vec<Polygon<f64>>,
    pub linestrings: Vec<LineString<f64>>,
    pub metadata: DatasetMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetMetadata {
    pub size: usize,
    pub bounds: (f64, f64, f64, f64),
    pub distribution: String,
    pub generated_at: String,
}

impl Dataset {
    pub fn generate(config: &DatasetConfig) -> Result<Self> {
        let mut generator = DatasetGenerator::new(config.clone());
        generator.generate()
    }

    pub fn to_geojson(&self) -> FeatureCollection {
        let mut features = Vec::new();

        for (i, point) in self.points.iter().enumerate() {
            let geometry = Geometry::new(Value::Point(vec![point.x(), point.y()]));
            let mut feature = Feature {
                bbox: None,
                geometry: Some(geometry),
                id: Some(geojson::feature::Id::Number(i.into())),
                properties: None,
                foreign_members: None,
            };

            let mut properties = serde_json::Map::new();
            properties.insert("type".to_string(), "point".into());
            properties.insert("index".to_string(), i.into());
            feature.properties = Some(properties);

            features.push(feature);
        }

        for (i, polygon) in self.polygons.iter().enumerate() {
            let exterior: Vec<Vec<f64>> = polygon
                .exterior()
                .points()
                .map(|p| vec![p.x(), p.y()])
                .collect();

            let geometry = Geometry::new(Value::Polygon(vec![exterior]));
            let mut feature = Feature {
                bbox: None,
                geometry: Some(geometry),
                id: Some(geojson::feature::Id::Number((self.points.len() + i).into())),
                properties: None,
                foreign_members: None,
            };

            let mut properties = serde_json::Map::new();
            properties.insert("type".to_string(), "polygon".into());
            properties.insert("index".to_string(), i.into());
            feature.properties = Some(properties);

            features.push(feature);
        }

        FeatureCollection {
            bbox: None,
            features,
            foreign_members: None,
        }
    }

    pub fn save_geojson<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let geojson = self.to_geojson();
        let json = serde_json::to_string_pretty(&geojson)?;
        let mut file = File::create(path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn random_point(&self, seed: u64) -> Option<Point<f64>> {
        if self.points.is_empty() {
            return None;
        }
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let idx = rng.gen_range(0..self.points.len());
        Some(self.points[idx])
    }

    pub fn random_polygon(&self, seed: u64) -> Option<Polygon<f64>> {
        if self.polygons.is_empty() {
            return None;
        }
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let idx = rng.gen_range(0..self.polygons.len());
        Some(self.polygons[idx].clone())
    }

    pub fn random_point_pairs(&self, count: usize, seed: u64) -> Vec<(Point<f64>, Point<f64>)> {
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
        let mut pairs = Vec::with_capacity(count);

        for _ in 0..count {
            if self.points.len() < 2 {
                break;
            }
            let idx1 = rng.gen_range(0..self.points.len());
            let idx2 = rng.gen_range(0..self.points.len());
            pairs.push((self.points[idx1], self.points[idx2]));
        }

        pairs
    }
}
