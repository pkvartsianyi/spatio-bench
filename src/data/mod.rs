pub mod generator;
pub mod types;

pub use generator::DatasetGenerator;
pub use types::*;

use anyhow::Result;
use geo_types::Point;
use geojson::{Feature, FeatureCollection, Geometry, Value};

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use wkt::TryFromWkt;

#[derive(Debug, Deserialize)]
struct PortoRow {
    #[serde(rename = "source_point")]
    source_point: String,
}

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

    pub fn from_csv<P: AsRef<Path>>(path: P, limit: Option<usize>) -> Result<Self> {
        let file = File::open(path)?;
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .from_reader(file);

        let mut points = Vec::new();

        for result in rdr.deserialize() {
            let record: PortoRow = result?;

            // Parse WKT "POINT(-8.618643 41.141412)"
            // wkt crate can parse string to Geometry
            if let Ok(point) = Point::<f64>::try_from_wkt_str(&record.source_point) {
                points.push(point);
            }

            if let Some(l) = limit {
                if points.len() >= l {
                    break;
                }
            }
        }

        Ok(Self {
            points: points.clone(),
            metadata: DatasetMetadata {
                size: points.len(),
                bounds: (-180.0, -90.0, 180.0, 90.0), // Approximate/Unknown for now
                distribution: "Real (Porto)".to_string(),
                generated_at: chrono::Utc::now().to_rfc3339(),
            },
        })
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
}
