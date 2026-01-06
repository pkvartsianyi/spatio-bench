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
                ).await
            })
        }).context("Failed to enable PostGIS extension")?;

        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                 system.client.execute(
                    "CREATE TABLE IF NOT EXISTS spatial_points (
                        id BIGINT PRIMARY KEY,
                        lon DOUBLE PRECISION NOT NULL,
                        lat DOUBLE PRECISION NOT NULL,
                        data TEXT
                    )", 
                    &[]
                ).await
            })
        }).context("Failed to create table")?;

        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                 system.client.execute(
                    "SELECT AddGeometryColumn('spatial_points', 'geom', 4326, 'POINT', 2)", 
                    &[]
                ).await
            })
        }).ok(); // Ignore if exists? Or check first. simpler to catch error.

        Ok(system)
    }

    fn name(&self) -> &str {
        "PostGIS"
    }

    fn ingest_data(&mut self, dataset: &Dataset) -> Result<Duration> {
        let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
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
                })
            })
        });

        result?;
        Ok(duration)
    }

    fn build_spatial_index(&mut self) -> Result<Duration> {
         let (result, duration) = measure_time(|| -> Result<()> {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    self.client.execute(
                        &format!("CREATE INDEX IF NOT EXISTS idx_{}_geom ON {} USING GIST (geom)", self.table_name, self.table_name),
                        &[]
                    ).await?;
                    Ok::<(), anyhow::Error>(())
                })
            })
         });
         result?;
         Ok(duration)
    }

    fn distance_calculation(
        &self,
        point_pairs: &[(Point<f64>, Point<f64>)],
    ) -> Result<Option<(usize, Duration)>> {
        let (result, duration) = measure_time(|| -> Result<usize> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let stmt = self.client.prepare(
                        "SELECT ST_Distance(ST_SetSRID(ST_MakePoint($1, $2), 4326), ST_SetSRID(ST_MakePoint($3, $4), 4326), true)"
                    ).await?;

                    let mut count = 0;
                    for (p1, p2) in point_pairs {
                        let _rows = self.client.query_one(&stmt, &[&p1.x(), &p1.y(), &p2.x(), &p2.y()]).await?;
                        count += 1;
                    }
                    Ok::<usize, anyhow::Error>(count)
                })
            })
        });

        let count = result?;
        Ok(Some((count, duration)))
    }

    fn cleanup(&mut self) -> Result<()> {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                self.client.execute(
                    &format!("DROP TABLE IF EXISTS {}", self.table_name), 
                    &[]
                ).await?;
                Ok::<(), anyhow::Error>(())
            })
        })
    }
}
