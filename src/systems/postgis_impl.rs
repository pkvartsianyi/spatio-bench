use super::{measure_time, GeoSystem};
use crate::data::Dataset;
use anyhow::{Context, Result};
use geo_types::Point;
use std::time::Duration;
use tokio_postgres::{NoTls, Client};

pub struct PostGISSystem {
    client: Client,
    table_name: String,
}

use async_trait::async_trait;

#[async_trait]
impl GeoSystem for PostGISSystem {
    fn new() -> Result<Self> {
        let (client, connection) = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                tokio_postgres::connect("host=0.0.0.0 user=postgres password=postgres dbname=spatio_bench", NoTls).await
            })
        }).context("Failed to connect to PostGIS")?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("connection error: {}", e);
            }
        });

        let system = Self {
            client,
            table_name: "spatial_points".to_string(),
        };
        
        // Initialize
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                 system.client.execute(
                    "CREATE EXTENSION IF NOT EXISTS postgis", 
                    &[]
                ).await?;
                
                system.client.execute(
                    "CREATE TABLE IF NOT EXISTS spatial_points (
                        id BIGINT PRIMARY KEY,
                        lon DOUBLE PRECISION NOT NULL,
                        lat DOUBLE PRECISION NOT NULL,
                        data TEXT
                    )", 
                    &[]
                ).await?;

                let _ = system.client.execute(
                    "SELECT AddGeometryColumn('spatial_points', 'geom', 4326, 'POINT', 2)", 
                    &[]
                ).await;
                Ok::<(), anyhow::Error>(())
            })
        }).context("Failed to enable PostGIS extension or create table")?;

        Ok(system)
    }

    fn name(&self) -> &str {
        "PostGIS"
    }

    async fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| async {
            // Ensure table exists (may have been dropped by cleanup)
            self.client.execute(
                "CREATE TABLE IF NOT EXISTS spatial_points (
                    id BIGINT PRIMARY KEY,
                    lon DOUBLE PRECISION NOT NULL,
                    lat DOUBLE PRECISION NOT NULL,
                    data TEXT,
                    geom geometry(Point, 4326)
                )",
                &[]
            ).await?;

            // Clear existing data
            self.client.execute(
                &format!("TRUNCATE TABLE {}", self.table_name),
                &[]
            ).await?;

            let transaction = self.client.transaction().await?;
            
            let stmt = transaction.prepare(
                 &format!(
                    "INSERT INTO {} (id, lon, lat, data, geom) VALUES ($1, $2, $3, $4, ST_SetSRID(ST_MakePoint($2, $3), 4326))",
                    self.table_name
                )
            ).await?;

            for (idx, point) in dataset.points.iter().enumerate() {
                let data = format!("point_{}", idx);
                let idx_val = idx as i64;
                let x = point.x();
                let y = point.y();
                transaction.execute(
                    &stmt, 
                    &[&idx_val, &x, &y, &data]
                ).await?;
            }
            
            transaction.commit().await?;
            Ok::<(), anyhow::Error>(())
        }).await;

        result?;
        Ok(duration)
    }

    async fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        // Construct a small polygon around the point to simulate a query polygon
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        let wkt_polygon = format!("POLYGON(({} {}, {} {}, {} {}, {} {}))", 
            x - buffer, y - buffer, 
            x + buffer, y - buffer, 
            x, y + buffer, 
            x - buffer, y - buffer);

        let query = format!("SELECT count(*) FROM {} WHERE ST_Contains(ST_GeomFromText($1, 4326), geom)", self.table_name);
        
        let (result, duration) = measure_time(|| async {
            let row = self.client.query_one(
                &query,
                &[&wkt_polygon]
            ).await?;
            Ok::<i64, anyhow::Error>(row.get(0))
        }).await;
        result?;
        Ok(Some(duration))
    }

    async fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        let wkt_polygon = format!("POLYGON(({} {}, {} {}, {} {}, {} {}))", 
            x - buffer, y - buffer, 
            x + buffer, y - buffer, 
            x, y + buffer, 
            x - buffer, y - buffer);

        let query = format!("SELECT count(*) FROM {} WHERE ST_Contains(ST_GeomFromText($1, 4326), geom)", self.table_name);
        
        let (result, duration) = measure_time(|| async {
            let mut results = Vec::with_capacity(count);
            // Prepare statement for efficiency in batch
            let stmt = self.client.prepare(&query).await?;
            
            for _ in 0..count {
                let row = self.client.query_one(&stmt, &[&wkt_polygon]).await?;
                results.push(row.get(0));
            }
            Ok::<Vec<i64>, anyhow::Error>(results)
        }).await;
        result?;
        Ok(Some(duration))
    }
    
    async fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        let query = format!("SELECT count(*) FROM {} WHERE ST_DWithin(geom::geography, ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography, $3)", self.table_name);
        
        let (result, duration) = measure_time(|| async {
             // radius is in meters if we assume geography
            let row = self.client.query_one(
                &query,
                &[&center.x(), &center.y(), &radius]
            ).await?;
            Ok::<i64, anyhow::Error>(row.get(0))
        }).await;
        result?;
        Ok(Some(duration))
    }

    async fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let id = 999999999i64; // High ID
        let data = "single_insert";
        let x = point.x();
        let y = point.y();
        let query = format!("INSERT INTO {} (id, lon, lat, data, geom) VALUES ($1, $2, $3, $4, ST_SetSRID(ST_MakePoint($2, $3), 4326))", self.table_name);

        let (result, duration) = measure_time(|| async {
             self.client.execute(
                 &query,
                 &[&id, &x, &y, &data]
             ).await?;
             Ok::<(), anyhow::Error>(())
        }).await;
        result?;
        Ok(Some(duration))
    }

    async fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
        let id_val = id as i64;
        let query = format!("SELECT * FROM {} WHERE id = $1", self.table_name);
        let (result, duration) = measure_time(|| async {
             let _row = self.client.query_opt(
                 &query,
                 &[&id_val]
             ).await?;
             Ok::<(), anyhow::Error>(())
        }).await;
        result?;
        Ok(Some(duration))
    }

    async fn update_geometry(&mut self, id: usize, new_point: Point<f64>) -> Result<Option<Duration>> {
        let id_val = id as i64;
        let x = new_point.x();
        let y = new_point.y();
        let query = format!("UPDATE {} SET geom = ST_SetSRID(ST_MakePoint($2, $3), 4326), lon = $2, lat = $3 WHERE id = $1", self.table_name);

        let (result, duration) = measure_time(|| async {
             self.client.execute(
                 &query,
                 &[&id_val, &x, &y]
             ).await?;
             Ok::<(), anyhow::Error>(())
        }).await;
        result?;
        Ok(Some(duration))
    }

    async fn cleanup(&mut self) -> Result<()> {
        self.client.execute(
            &format!("DROP TABLE IF EXISTS {}", self.table_name), 
            &[]
        ).await?;
        Ok(())
    }
}
