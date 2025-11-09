//! Common data types used throughout the data generation module

use geo_types::Point;
use serde::{Deserialize, Serialize};

/// A geographic bounding box
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min_lon: f64,
    pub min_lat: f64,
    pub max_lon: f64,
    pub max_lat: f64,
}

impl BoundingBox {
    /// Create a new bounding box
    pub fn new(min_lon: f64, min_lat: f64, max_lon: f64, max_lat: f64) -> Self {
        Self {
            min_lon,
            min_lat,
            max_lon,
            max_lat,
        }
    }

    /// Create a bounding box from a tuple
    pub fn from_tuple(bounds: (f64, f64, f64, f64)) -> Self {
        Self::new(bounds.0, bounds.1, bounds.2, bounds.3)
    }

    /// Convert to tuple format
    pub fn to_tuple(&self) -> (f64, f64, f64, f64) {
        (self.min_lon, self.min_lat, self.max_lon, self.max_lat)
    }

    /// Check if a point is within this bounding box
    pub fn contains_point(&self, point: &Point<f64>) -> bool {
        point.x() >= self.min_lon
            && point.x() <= self.max_lon
            && point.y() >= self.min_lat
            && point.y() <= self.max_lat
    }

    /// Get the center point of the bounding box
    pub fn center(&self) -> Point<f64> {
        let lon = (self.min_lon + self.max_lon) / 2.0;
        let lat = (self.min_lat + self.max_lat) / 2.0;
        Point::new(lon, lat)
    }

    /// Get the width (longitude span) of the bounding box
    pub fn width(&self) -> f64 {
        self.max_lon - self.min_lon
    }

    /// Get the height (latitude span) of the bounding box
    pub fn height(&self) -> f64 {
        self.max_lat - self.min_lat
    }

    /// Get the area of the bounding box (in square degrees)
    pub fn area(&self) -> f64 {
        self.width() * self.height()
    }
}

/// Predefined geographic regions for testing
pub struct PredefinedRegions;

impl PredefinedRegions {
    /// Continental United States
    pub fn continental_us() -> BoundingBox {
        BoundingBox::new(-125.0, 25.0, -65.0, 50.0)
    }

    /// Europe
    pub fn europe() -> BoundingBox {
        BoundingBox::new(-10.0, 35.0, 40.0, 70.0)
    }

    /// Asia Pacific
    pub fn asia_pacific() -> BoundingBox {
        BoundingBox::new(60.0, -10.0, 180.0, 50.0)
    }

    /// World (full extent)
    pub fn world() -> BoundingBox {
        BoundingBox::new(-180.0, -90.0, 180.0, 90.0)
    }

    /// Small test region (San Francisco Bay Area)
    pub fn san_francisco_bay() -> BoundingBox {
        BoundingBox::new(-122.5, 37.2, -121.8, 37.9)
    }

    /// Medium test region (California)
    pub fn california() -> BoundingBox {
        BoundingBox::new(-124.5, 32.5, -114.0, 42.0)
    }
}

/// Feature type for categorizing geospatial features
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FeatureType {
    Point,
    LineString,
    Polygon,
    MultiPoint,
    MultiLineString,
    MultiPolygon,
}

impl std::fmt::Display for FeatureType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FeatureType::Point => write!(f, "Point"),
            FeatureType::LineString => write!(f, "LineString"),
            FeatureType::Polygon => write!(f, "Polygon"),
            FeatureType::MultiPoint => write!(f, "MultiPoint"),
            FeatureType::MultiLineString => write!(f, "MultiLineString"),
            FeatureType::MultiPolygon => write!(f, "MultiPolygon"),
        }
    }
}

/// A feature with associated properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoFeature {
    pub id: usize,
    pub feature_type: FeatureType,
    pub properties: serde_json::Map<String, serde_json::Value>,
}

impl GeoFeature {
    pub fn new(id: usize, feature_type: FeatureType) -> Self {
        Self {
            id,
            feature_type,
            properties: serde_json::Map::new(),
        }
    }

    pub fn with_property(mut self, key: String, value: serde_json::Value) -> Self {
        self.properties.insert(key, value);
        self
    }
}

/// Statistics about a generated dataset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetStatistics {
    pub total_features: usize,
    pub point_count: usize,
    pub linestring_count: usize,
    pub polygon_count: usize,
    pub bounding_box: BoundingBox,
    pub generation_time_ms: u64,
}

impl DatasetStatistics {
    pub fn new() -> Self {
        Self {
            total_features: 0,
            point_count: 0,
            linestring_count: 0,
            polygon_count: 0,
            bounding_box: BoundingBox::new(0.0, 0.0, 0.0, 0.0),
            generation_time_ms: 0,
        }
    }
}

impl Default for DatasetStatistics {
    fn default() -> Self {
        Self::new()
    }
}
