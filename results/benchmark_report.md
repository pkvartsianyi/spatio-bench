# Benchmark Report

Generated: 2026-01-09T09:16:01.902925+00:00

## Configuration

- Dataset Sizes: [10000, 100000]
- Number of Runs: 5
- Systems: ["Spatio", "SpatiaLite", "SurrealDB", "PostGIS", "Redis"]

## Summary

- Total Benchmarks: 58
- Total Duration: 3383.72s
- Overall Winner: Redis

### Winners by Operation

- **Read by ID**: Redis (throughput: 5.46)
- **Point in Polygon (Batch)**: SpatiaLite (throughput: 5.22)
- **Radius Query**: Redis (throughput: 6.64)
- **Update Geometry**: Redis (throughput: 7.10)
- **Data Ingestion**: Redis (throughput: 5.48)
- **Insert (Single)**: Redis (throughput: 5.42)
- **Point in Polygon (Single)**: SpatiaLite (throughput: 5.33)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 10000 | 2.58 | 303.98 | 82.52 | 37.88 | 105.69 |
| Spatio | Point in Polygon (Single) | 10000 | 2.96 | 1.83 | 84.45 | 38.09 | 94.22 |
| Spatio | Radius Query | 10000 | 2.87 | 0.90 | 85.79 | 38.29 | 98.33 |
| Spatio | Insert (Single) | 10000 | 2.63 | 0.22 | 83.84 | 38.31 | 105.38 |
| Spatio | Read by ID | 10000 | 2.50 | 0.02 | 82.02 | 38.34 | 108.33 |
| Spatio | Update Geometry | 10000 | 2.91 | 1.00 | 83.40 | 38.35 | 94.76 |
| SpatiaLite | Data Ingestion | 10000 | 1.31 | 679.33 | 70.73 | 67.96 | 180.64 |
| SpatiaLite | Point in Polygon (Single) | 10000 | 5.33 | 0.29 | 60.33 | 70.45 | 38.71 |
| SpatiaLite | Point in Polygon (Batch) | 10000 | 5.22 | 3.34 | 60.33 | 70.73 | 39.52 |
| SpatiaLite | Radius Query | 10000 | 5.17 | 0.13 | 59.69 | 42.77 | 39.47 |
| SpatiaLite | Insert (Single) | 10000 | 3.40 | 0.09 | 71.61 | 45.00 | 70.59 |
| SpatiaLite | Read by ID | 10000 | 5.36 | 0.02 | 60.62 | 44.52 | 38.62 |
| SpatiaLite | Update Geometry | 10000 | 5.39 | 0.06 | 60.44 | 44.58 | 38.30 |
| SurrealDB | Data Ingestion | 10000 | 0.77 | 1069.46 | 102.22 | 57.38 | 432.31 |
| SurrealDB | Insert (Single) | 10000 | 0.58 | 0.59 | 88.09 | 59.35 | 496.77 |
| SurrealDB | Read by ID | 10000 | 0.89 | 0.26 | 98.14 | 44.34 | 359.00 |
| SurrealDB | Update Geometry | 10000 | 1.57 | 0.12 | 108.79 | 40.35 | 223.75 |
| PostGIS | Data Ingestion | 10000 | 0.33 | 3004.12 | 21.15 | 34.71 | 267.55 |
| PostGIS | Point in Polygon (Single) | 10000 | 0.45 | 6.52 | 24.28 | 30.02 | 219.74 |
| PostGIS | Point in Polygon (Batch) | 10000 | 0.36 | 521.87 | 20.89 | 25.01 | 245.32 |
| PostGIS | Radius Query | 10000 | 0.18 | 51.00 | 17.66 | 15.79 | 426.01 |
| PostGIS | Insert (Single) | 10000 | 0.30 | 1.24 | 19.92 | 14.91 | 279.90 |
| PostGIS | Read by ID | 10000 | 0.45 | 0.85 | 24.37 | 17.57 | 218.36 |
| PostGIS | Update Geometry | 10000 | 0.32 | 2.22 | 21.98 | 15.92 | 287.63 |
| Redis | Data Ingestion | 10000 | 5.48 | 132.65 | 20.88 | 18.58 | 15.99 |
| Redis | Radius Query | 10000 | 6.64 | 8.46 | 20.00 | 18.65 | 12.81 |
| Redis | Insert (Single) | 10000 | 5.42 | 6.58 | 15.67 | 18.38 | 13.28 |
| Redis | Read by ID | 10000 | 5.46 | 5.76 | 17.98 | 18.10 | 14.46 |
| Redis | Update Geometry | 10000 | 7.10 | 5.83 | 19.65 | 18.28 | 11.83 |
| Spatio | Data Ingestion | 100000 | 0.25 | 3465.74 | 82.77 | 235.35 | 1082.62 |
| Spatio | Point in Polygon (Single) | 100000 | 0.30 | 10.64 | 86.98 | 233.61 | 967.43 |
| Spatio | Radius Query | 100000 | 0.27 | 11.36 | 82.40 | 210.92 | 1002.21 |
| Spatio | Insert (Single) | 100000 | 0.51 | 0.04 | 84.90 | 250.45 | 545.65 |
| Spatio | Read by ID | 100000 | 1.05 | 0.00 | 99.05 | 276.87 | 306.66 |
| Spatio | Update Geometry | 100000 | 1.05 | 1.49 | 98.76 | 279.73 | 307.82 |
| SpatiaLite | Data Ingestion | 100000 | 0.55 | 1819.25 | 100.19 | 320.00 | 597.06 |
| SpatiaLite | Point in Polygon (Single) | 100000 | 0.53 | 0.19 | 96.34 | 55.05 | 591.90 |
| SpatiaLite | Point in Polygon (Batch) | 100000 | 0.55 | 3.18 | 98.18 | 61.12 | 578.91 |
| SpatiaLite | Radius Query | 100000 | 0.40 | 0.23 | 94.88 | 47.35 | 780.92 |
| SpatiaLite | Insert (Single) | 100000 | 0.14 | 0.36 | 85.64 | 47.19 | 1983.26 |
| SpatiaLite | Read by ID | 100000 | 0.14 | 0.16 | 84.08 | 46.95 | 2045.89 |
| SpatiaLite | Update Geometry | 100000 | 0.46 | 0.05 | 89.24 | 45.75 | 633.74 |
| SurrealDB | Data Ingestion | 100000 | 0.18 | 4885.02 | 111.67 | 144.02 | 2035.48 |
| SurrealDB | Insert (Single) | 100000 | 0.06 | 0.61 | 84.33 | 78.97 | 4765.34 |
| SurrealDB | Read by ID | 100000 | 0.07 | 0.27 | 90.42 | 78.80 | 4502.64 |
| SurrealDB | Update Geometry | 100000 | 0.06 | 0.46 | 89.75 | 78.24 | 4619.42 |
| PostGIS | Data Ingestion | 100000 | 0.02 | 63089.59 | 16.56 | 41.39 | 4718.27 |
| PostGIS | Point in Polygon (Single) | 100000 | 0.02 | 1114.78 | 16.63 | 12.07 | 3505.06 |
| PostGIS | Point in Polygon (Batch) | 100000 | 0.00 | 167227.78 | 4.18 | 8.89 | 8131.93 |
| PostGIS | Radius Query | 100000 | 0.02 | 2557.11 | 15.09 | 8.17 | 4371.26 |
| PostGIS | Insert (Single) | 100000 | 0.01 | 6.18 | 15.23 | 7.74 | 4730.73 |
| PostGIS | Read by ID | 100000 | 0.03 | 2.84 | 20.51 | 8.57 | 2988.57 |
| PostGIS | Update Geometry | 100000 | 0.02 | 4.14 | 16.95 | 8.30 | 4266.08 |
| Redis | Data Ingestion | 100000 | 0.99 | 886.04 | 23.95 | 10.93 | 97.46 |
| Redis | Radius Query | 100000 | 0.90 | 4.14 | 22.58 | 10.57 | 103.45 |
| Redis | Insert (Single) | 100000 | 0.97 | 3.30 | 25.44 | 10.97 | 104.40 |
| Redis | Read by ID | 100000 | 1.04 | 2.99 | 26.14 | 10.78 | 99.64 |
| Redis | Update Geometry | 100000 | 0.91 | 4.32 | 22.54 | 10.83 | 101.50 |

## Key Insights

- Redis has the lowest average memory footprint across all operations
- PostGIS demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

