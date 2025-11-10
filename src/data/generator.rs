
use super::{Dataset, DatasetConfig, DatasetMetadata, DistributionType};
use anyhow::Result;
use chrono::Utc;
use geo_types::{Coord, LineString, Point, Polygon};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rand_distr::{Distribution, Normal};

pub struct DatasetGenerator {
    config: DatasetConfig,
    rng: StdRng,
}

impl DatasetGenerator {
    pub fn new(config: DatasetConfig) -> Self {
        let rng = match config.seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_entropy(),
        };

        Self { config, rng }
    }

    pub fn generate(&mut self) -> Result<Dataset> {
        let points = self.generate_points(self.config.size);
        let polygons = self.generate_polygons(10); 
        let linestrings = self.generate_linestrings(self.config.size / 50); 

        let metadata = DatasetMetadata {
            size: self.config.size,
            bounds: self.config.bounds,
            distribution: format!("{:?}", self.config.distribution),
            generated_at: Utc::now().to_rfc3339(),
        };

        Ok(Dataset {
            points,
            polygons,
            linestrings,
            metadata,
        })
    }

    fn generate_points(&mut self, count: usize) -> Vec<Point<f64>> {
        match self.config.distribution {
            DistributionType::Uniform => self.generate_uniform_points(count),
            DistributionType::Clustered => self.generate_clustered_points(count),
            DistributionType::Grid => self.generate_grid_points(count),
        }
    }

    fn generate_uniform_points(&mut self, count: usize) -> Vec<Point<f64>> {
        let (min_lon, min_lat, max_lon, max_lat) = self.config.bounds;
        let mut points = Vec::with_capacity(count);

        for _ in 0..count {
            let lon = self.rng.gen_range(min_lon..max_lon);
            let lat = self.rng.gen_range(min_lat..max_lat);
            points.push(Point::new(lon, lat));
        }

        points
    }

    fn generate_clustered_points(&mut self, count: usize) -> Vec<Point<f64>> {
        let (min_lon, min_lat, max_lon, max_lat) = self.config.bounds;
        let mut points = Vec::with_capacity(count);

        let num_clusters = self.rng.gen_range(5..=10);
        let mut clusters = Vec::new();

        for _ in 0..num_clusters {
            let center_lon = self.rng.gen_range(min_lon..max_lon);
            let center_lat = self.rng.gen_range(min_lat..max_lat);
            clusters.push((center_lon, center_lat));
        }

        let std_dev = 2.0;

        for _ in 0..count {
            let cluster_idx = self.rng.gen_range(0..clusters.len());
            let (center_lon, center_lat) = clusters[cluster_idx];

            let normal_lon = Normal::new(center_lon, std_dev).unwrap();
            let normal_lat = Normal::new(center_lat, std_dev);

            let mut lon = normal_lon.sample(&mut self.rng);
            let mut lat = normal_lat.unwrap().sample(&mut self.rng);

            lon = lon.clamp(min_lon, max_lon);
            lat = lat.clamp(min_lat, max_lat);

            points.push(Point::new(lon, lat));
        }

        points
    }

    fn generate_grid_points(&mut self, count: usize) -> Vec<Point<f64>> {
        let (min_lon, min_lat, max_lon, max_lat) = self.config.bounds;
        let mut points = Vec::with_capacity(count);

        let grid_size = (count as f64).sqrt().ceil() as usize;
        let lon_step = (max_lon - min_lon) / grid_size as f64;
        let lat_step = (max_lat - min_lat) / grid_size as f64;

        let jitter_amount = lon_step.min(lat_step) * 0.1;

        for i in 0..grid_size {
            for j in 0..grid_size {
                if points.len() >= count {
                    break;
                }

                let base_lon = min_lon + (i as f64 * lon_step);
                let base_lat = min_lat + (j as f64 * lat_step);

                let jitter_lon = self.rng.gen_range(-jitter_amount..jitter_amount);
                let jitter_lat = self.rng.gen_range(-jitter_amount..jitter_amount);

                let lon = (base_lon + jitter_lon).clamp(min_lon, max_lon);
                let lat = (base_lat + jitter_lat).clamp(min_lat, max_lat);

                points.push(Point::new(lon, lat));
            }
            if points.len() >= count {
                break;
            }
        }

        points
    }

    fn generate_polygons(&mut self, count: usize) -> Vec<Polygon<f64>> {
        let (min_lon, min_lat, max_lon, max_lat) = self.config.bounds;
        let mut polygons = Vec::with_capacity(count);

        for _ in 0..count {
            let center_lon = self.rng.gen_range(min_lon..max_lon);
            let center_lat = self.rng.gen_range(min_lat..max_lat);

            let radius = self.rng.gen_range(0.5..5.0);

            let num_vertices = self.rng.gen_range(5..=10);

            let mut coords = Vec::with_capacity(num_vertices + 1);

            for i in 0..num_vertices {
                let angle = (i as f64 / num_vertices as f64) * 2.0 * std::f64::consts::PI;

                let r = radius * self.rng.gen_range(0.8..1.2);

                let lon = center_lon + r * angle.cos();
                let lat = center_lat + r * angle.sin();

                coords.push(Coord { x: lon, y: lat });
            }

            coords.push(coords[0]);

            let linestring = LineString::from(coords);
            polygons.push(Polygon::new(linestring, vec![]));
        }

        polygons
    }

    fn generate_linestrings(&mut self, count: usize) -> Vec<LineString<f64>> {
        let (min_lon, min_lat, max_lon, max_lat) = self.config.bounds;
        let mut linestrings = Vec::with_capacity(count);

        for _ in 0..count {
            let num_points = self.rng.gen_range(3..=20);
            let mut coords = Vec::with_capacity(num_points);

            let mut lon = self.rng.gen_range(min_lon..max_lon);
            let mut lat = self.rng.gen_range(min_lat..max_lat);
            coords.push(Coord { x: lon, y: lat });

            for _ in 1..num_points {
                let step = self.rng.gen_range(0.1..1.0);
                let angle = self.rng.gen_range(0.0..(2.0 * std::f64::consts::PI));

                lon = (lon + step * angle.cos()).clamp(min_lon, max_lon);
                lat = (lat + step * angle.sin()).clamp(min_lat, max_lat);

                coords.push(Coord { x: lon, y: lat });
            }

            linestrings.push(LineString::from(coords));
        }

        linestrings
    }
}
