# Benchmark Report

Generated: 2026-01-10T00:25:50.836984+00:00

## Configuration

- Dataset Sizes: [1000, 5000]
- Number of Runs: 2
- Systems: ["Spatio", "SpatiaLite", "SurrealDB", "PostGIS", "Redis", "Spatio Server"]

## Summary

- Total Benchmarks: 66
- Total Duration: 68.93s
- Overall Winner: Redis

### Winners by Operation

- **Radius Query**: Spatio (throughput: 72.04)
- **Read by ID**: Redis (throughput: 85.46)
- **Update Geometry**: Redis (throughput: 75.43)
- **Insert (Single)**: Spatio (throughput: 76.11)
- **Data Ingestion**: Spatio (throughput: 68.43)
- **Point in Polygon (Single)**: Spatio (throughput: 69.73)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 1000 | 68.43 | 6.87 | 0.20 | 13.96 | 0.15 |
| Spatio | Point in Polygon (Single) | 1000 | 69.73 | 0.04 | 0.21 | 14.73 | 0.15 |
| Spatio | Radius Query | 1000 | 72.04 | 0.04 | 0.20 | 14.91 | 0.14 |
| Spatio | Insert (Single) | 1000 | 76.11 | 0.01 | 0.20 | 14.96 | 0.13 |
| Spatio | Read by ID | 1000 | 70.19 | 0.00 | 0.21 | 15.00 | 0.15 |
| Spatio | Update Geometry | 1000 | 72.90 | 0.02 | 0.20 | 15.04 | 0.14 |
| SpatiaLite | Data Ingestion | 1000 | 41.08 | 17.20 | 0.30 | 44.62 | 0.25 |
| SpatiaLite | Point in Polygon (Single) | 1000 | 42.22 | 0.10 | 0.40 | 49.88 | 0.25 |
| SpatiaLite | Radius Query | 1000 | 37.59 | 0.14 | 0.44 | 49.75 | 0.28 |
| SpatiaLite | Insert (Single) | 1000 | 40.10 | 0.05 | 0.45 | 50.14 | 0.26 |
| SpatiaLite | Read by ID | 1000 | 41.26 | 0.02 | 0.41 | 50.31 | 0.26 |
| SpatiaLite | Update Geometry | 1000 | 41.25 | 0.05 | 0.41 | 50.25 | 0.26 |
| SurrealDB | Data Ingestion | 1000 | 17.37 | 45.24 | 0.82 | 52.44 | 0.63 |
| SurrealDB | Insert (Single) | 1000 | 18.90 | 0.07 | 1.07 | 55.45 | 0.60 |
| SurrealDB | Read by ID | 1000 | 8.22 | 0.13 | 16.81 | 54.11 | 3.67 |
| SurrealDB | Update Geometry | 1000 | 14.96 | 0.14 | 1.16 | 52.62 | 0.76 |
| PostGIS | Data Ingestion | 1000 | 4.32 | 223.23 | 27.18 | 52.10 | 9.87 |
| PostGIS | Point in Polygon (Single) | 1000 | 3.72 | 1.10 | 24.31 | 48.16 | 10.55 |
| PostGIS | Radius Query | 1000 | 3.88 | 3.24 | 22.59 | 48.16 | 9.58 |
| PostGIS | Insert (Single) | 1000 | 4.84 | 0.89 | 12.48 | 48.16 | 5.17 |
| PostGIS | Read by ID | 1000 | 4.33 | 0.73 | 24.29 | 48.16 | 9.05 |
| PostGIS | Update Geometry | 1000 | 4.75 | 1.15 | 26.26 | 48.16 | 8.75 |
| Redis | Data Ingestion | 1000 | 57.44 | 3.93 | 0.10 | 48.38 | 0.18 |
| Redis | Radius Query | 1000 | 67.63 | 1.15 | 0.11 | 48.38 | 0.15 |
| Redis | Insert (Single) | 1000 | 54.13 | 1.67 | 0.12 | 48.39 | 0.19 |
| Redis | Read by ID | 1000 | 85.46 | 1.12 | 0.12 | 48.39 | 0.12 |
| Redis | Update Geometry | 1000 | 75.43 | 2.43 | 0.10 | 48.39 | 0.13 |
| Spatio Server | Data Ingestion | 1000 | 1.84 | 533.85 | 19.51 | 25.55 | 18.13 |
| Spatio Server | Point in Polygon (Single) | 1000 | 1.87 | 0.58 | 24.52 | 19.10 | 21.05 |
| Spatio Server | Radius Query | 1000 | 1.87 | 0.74 | 22.06 | 19.16 | 19.55 |
| Spatio Server | Insert (Single) | 1000 | 1.72 | 0.61 | 23.38 | 17.53 | 22.10 |
| Spatio Server | Read by ID | 1000 | 1.72 | 1.05 | 23.39 | 17.97 | 22.20 |
| Spatio Server | Update Geometry | 1000 | 1.38 | 0.53 | 20.21 | 14.83 | 24.90 |
| Spatio | Data Ingestion | 5000 | 20.73 | 39.42 | 0.71 | 31.75 | 0.52 |
| Spatio | Point in Polygon (Single) | 5000 | 18.22 | 0.15 | 0.84 | 32.45 | 0.61 |
| Spatio | Radius Query | 5000 | 20.67 | 0.13 | 0.85 | 32.52 | 0.53 |
| Spatio | Insert (Single) | 5000 | 21.13 | 0.01 | 0.80 | 32.53 | 0.52 |
| Spatio | Read by ID | 5000 | 20.95 | 0.00 | 0.80 | 32.81 | 0.52 |
| Spatio | Update Geometry | 5000 | 22.97 | 0.08 | 0.77 | 32.91 | 0.48 |
| SpatiaLite | Data Ingestion | 5000 | 10.57 | 85.61 | 1.14 | 60.34 | 1.08 |
| SpatiaLite | Point in Polygon (Single) | 5000 | 10.48 | 0.13 | 18.22 | 61.17 | 3.04 |
| SpatiaLite | Radius Query | 5000 | 10.67 | 0.13 | 18.13 | 61.19 | 2.98 |
| SpatiaLite | Insert (Single) | 5000 | 10.74 | 0.06 | 18.46 | 61.17 | 3.00 |
| SpatiaLite | Read by ID | 5000 | 10.45 | 0.03 | 18.32 | 61.19 | 3.07 |
| SpatiaLite | Update Geometry | 5000 | 10.74 | 0.07 | 68.06 | 61.20 | 8.54 |
| SurrealDB | Data Ingestion | 5000 | 4.01 | 217.36 | 112.56 | 60.65 | 36.16 |
| SurrealDB | Insert (Single) | 5000 | 3.77 | 0.07 | 107.81 | 58.58 | 36.97 |
| SurrealDB | Read by ID | 5000 | 3.46 | 0.06 | 112.78 | 56.47 | 42.04 |
| SurrealDB | Update Geometry | 5000 | 3.33 | 0.14 | 107.45 | 52.62 | 41.68 |
| PostGIS | Data Ingestion | 5000 | 0.90 | 1105.97 | 23.88 | 52.63 | 43.11 |
| PostGIS | Point in Polygon (Single) | 5000 | 0.88 | 1.92 | 23.45 | 26.09 | 43.20 |
| PostGIS | Radius Query | 5000 | 0.91 | 10.69 | 23.50 | 15.94 | 42.08 |
| PostGIS | Insert (Single) | 5000 | 0.94 | 0.97 | 24.96 | 18.18 | 42.40 |
| PostGIS | Read by ID | 5000 | 0.94 | 0.65 | 24.82 | 18.67 | 42.15 |
| PostGIS | Update Geometry | 5000 | 0.93 | 1.20 | 24.47 | 18.46 | 42.24 |
| Redis | Data Ingestion | 5000 | 39.06 | 14.45 | 0.20 | 19.09 | 0.26 |
| Redis | Radius Query | 5000 | 47.63 | 0.59 | 0.17 | 19.13 | 0.21 |
| Redis | Insert (Single) | 5000 | 47.77 | 1.08 | 0.16 | 19.14 | 0.21 |
| Redis | Read by ID | 5000 | 40.88 | 2.91 | 0.16 | 19.17 | 0.25 |
| Redis | Update Geometry | 5000 | 40.52 | 2.30 | 0.16 | 19.17 | 0.25 |
| Spatio Server | Data Ingestion | 5000 | 0.31 | 3207.38 | 18.68 | 16.52 | 104.42 |
| Spatio Server | Point in Polygon (Single) | 5000 | 0.27 | 1.79 | 18.76 | 15.04 | 120.80 |
| Spatio Server | Radius Query | 5000 | 0.29 | 1.36 | 19.17 | 14.59 | 113.27 |
| Spatio Server | Insert (Single) | 5000 | 0.31 | 0.63 | 18.56 | 14.69 | 103.77 |
| Spatio Server | Read by ID | 5000 | 0.26 | 0.94 | 17.03 | 14.54 | 115.06 |
| Spatio Server | Update Geometry | 5000 | 0.34 | 0.70 | 19.96 | 16.13 | 100.99 |

## Key Insights

- Spatio Server has the lowest average memory footprint across all operations
- Redis demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

