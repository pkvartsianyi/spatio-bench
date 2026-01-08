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

    fn point_in_polygon_single(&self, point: Point<f64>) -> Result<Option<Duration>> {
        // Construct a small polygon around the point to simulate a query polygon
        // A simple triangle or box.
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        let wkt_polygon = format!("POLYGON(({} {}, {} {}, {} {}, {} {}))", 
            x - buffer, y - buffer, 
            x + buffer, y - buffer, 
            x, y + buffer, 
            x - buffer, y - buffer);

        let (result, duration) = measure_time(|| -> Result<i64> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let row = self.client.query_one(
                        &format!("SELECT count(*) FROM {} WHERE ST_Contains(ST_GeomFromText($1, 4326), geom)", self.table_name),
                        &[&wkt_polygon]
                    ).await?;
                    Ok::<i64, anyhow::Error>(row.get(0))
                })
             })
        });
        result?;
        Ok(Some(duration))
    }

    fn point_in_polygon_batch(&self, point: Point<f64>, count: usize) -> Result<Option<Duration>> {
        let x = point.x();
        let y = point.y();
        let buffer = 0.1;
        let wkt_polygon = format!("POLYGON(({} {}, {} {}, {} {}, {} {}))", 
            x - buffer, y - buffer, 
            x + buffer, y - buffer, 
            x, y + buffer, 
            x - buffer, y - buffer);

        let (result, duration) = measure_time(|| -> Result<Vec<i64>> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let mut results = Vec::with_capacity(count);
                    // Prepare statement for efficiency in batch
                    let stmt = self.client.prepare(
                         &format!("SELECT count(*) FROM {} WHERE ST_Contains(ST_GeomFromText($1, 4326), geom)", self.table_name)
                    ).await?;
                    
                    for _ in 0..count {
                        let row = self.client.query_one(&stmt, &[&wkt_polygon]).await?;
                        results.push(row.get(0));
                    }
                    Ok::<Vec<i64>, anyhow::Error>(results)
                })
             })
        });
        result?;
        Ok(Some(duration))
    }

    fn bbox_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
        // ST_MakeEnvelope(xmin, ymin, xmax, ymax, srid)
        let x = center.x();
        let y = center.y();
        let (result, duration) = measure_time(|| -> Result<i64> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    let row = self.client.query_one(
                        &format!("SELECT count(*) FROM {} WHERE geom && ST_MakeEnvelope($1, $2, $3, $4, 4326)", self.table_name),
                        &[&(x - radius), &(y - radius), &(x + radius), &(y + radius)]
                    ).await?;
                    Ok::<i64, anyhow::Error>(row.get(0))
                })
             })
        });
        result?;
        Ok(Some(duration))
    }
    
    fn radius_query(&self, center: Point<f64>, radius: f64) -> Result<Option<Duration>> {
         let (result, duration) = measure_time(|| -> Result<i64> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                     // radius is in meters if we assume geography or we use st_dwithin with cast if 4326 is lon/lat
                     // PostGIS ST_DWithin on geometry 4326 uses degrees. On geography it uses meters.
                     // The bench creates geometry(Point, 4326). 
                     // So radius passed in is likely in degrees for simple bench, 
                     // BUT benchmarking guide says "radius R".
                     // If we want meters, we should use geography or cast.
                     // For fairness, let's assume the argument passed in is appropriate for the projection.
                     // In execute_operation I passed 1000.0 (meters?). If geometry(4326), 1000 degrees is huge.
                     // Let's assume we cast to geography for radius query to be correct "radius in meters"
                     // OR we just use the value as is.
                     // Given user requirement "Redis (GEO)" which uses meters, we should probably compare apples to apples.
                     // ST_DWithin(geom::geography, ..., meters)
                    let row = self.client.query_one(
                        &format!("SELECT count(*) FROM {} WHERE ST_DWithin(geom::geography, ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography, $3)", self.table_name),
                        &[&center.x(), &center.y(), &radius]
                    ).await?;
                    Ok::<i64, anyhow::Error>(row.get(0))
                })
             })
        });
        result?;
        Ok(Some(duration))
    }

    fn insert_single(&mut self, point: Point<f64>) -> Result<Option<Duration>> {
        let (result, duration) = measure_time(|| -> Result<()> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                     let id = 999999999i64; // High ID
                     let data = "single_insert";
                     let x = point.x();
                     let y = point.y();
                     self.client.execute(
                         &format!("INSERT INTO {} (id, lon, lat, data, geom) VALUES ($1, $2, $3, $4, ST_SetSRID(ST_MakePoint($2, $3), 4326))", self.table_name),
                         &[&id, &x, &y, &data]
                     ).await?;
                     Ok::<(), anyhow::Error>(())
                })
             })
        });
        result?;
        Ok(Some(duration))
    }

    fn read_by_id(&self, id: usize) -> Result<Option<Duration>> {
         let (result, duration) = measure_time(|| -> Result<()> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                     let id_val = id as i64;
                     let _row = self.client.query_opt(
                         &format!("SELECT * FROM {} WHERE id = $1", self.table_name),
                         &[&id_val]
                     ).await?;
                     Ok::<(), anyhow::Error>(())
                })
             })
        });
        result?;
        Ok(Some(duration))
    }
    
    fn delete_by_id(&mut self, id: usize) -> Result<Option<Duration>> {
         let (result, duration) = measure_time(|| -> Result<()> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                     let id_val = id as i64;
                     self.client.execute(
                         &format!("DELETE FROM {} WHERE id = $1", self.table_name),
                         &[&id_val]
                     ).await?;
                     Ok::<(), anyhow::Error>(())
                })
             })
        });
        result?;
        Ok(Some(duration))
    }

    fn update_geometry(&mut self, id: usize, new_point: Point<f64>) -> Result<Option<Duration>> {
         let (result, duration) = measure_time(|| -> Result<()> {
             tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                     let id_val = id as i64;
                     let x = new_point.x();
                     let y = new_point.y();
                     self.client.execute(
                         &format!("UPDATE {} SET geom = ST_SetSRID(ST_MakePoint($2, $3), 4326), lon = $2, lat = $3 WHERE id = $1", self.table_name),
                         &[&id_val, &x, &y]
                     ).await?;
                     Ok::<(), anyhow::Error>(())
                })
             })
        });
        result?;
        Ok(Some(duration))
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
