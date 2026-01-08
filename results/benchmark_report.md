# Benchmark Report

Generated: 2026-01-08T15:42:43.807181+00:00

## Configuration

- Dataset Sizes: [10000, 100000]
- Number of Runs: 5
- Systems: ["Spatio", "SpatiaLite", "SurrealDB", "PostGIS", "Redis", "Tile38"]

## Summary

- Total Benchmarks: 22
- Total Duration: 307.67s
- Overall Winner: Spatio

### Winners by Operation

- **Data Ingestion**: Redis (throughput: 19.03)
- **Distance Calculation**: Spatio (throughput: 177.84)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 10000 | 9.68 | 89.54 | 21.49 | 38.50 | 9.25 |
| Spatio | Distance Calculation | 10000 | 177.84 | 0.00 | 0.07 | 39.95 | 0.14 |
| SpatiaLite | Data Ingestion | 10000 | 3.93 | 244.63 | 92.20 | 65.19 | 76.85 |
| SpatiaLite | Distance Calculation | 10000 | 132.37 | 0.91 | 0.10 | 68.41 | 0.19 |
| SurrealDB | Data Ingestion | 10000 | 1.13 | 715.75 | 107.46 | 103.19 | 306.88 |
| SurrealDB | Distance Calculation | 10000 | 68.01 | 2.31 | 0.13 | 113.06 | 0.38 |
| PostGIS | Data Ingestion | 10000 | 0.49 | 2042.14 | 25.05 | 107.66 | 205.67 |
| PostGIS | Distance Calculation | 10000 | 30.84 | 25.58 | 2.37 | 36.83 | 1.04 |
| Redis | Data Ingestion | 10000 | 19.03 | 45.17 | 2.65 | 27.93 | 1.73 |
| Redis | Distance Calculation | 10000 | 34.87 | 22.56 | 0.14 | 26.77 | 0.73 |
| Tile38 | Data Ingestion | 10000 | 0.51 | 1943.31 | 26.03 | 22.54 | 201.13 |
| Spatio | Data Ingestion | 100000 | 1.12 | 833.35 | 97.62 | 262.11 | 284.05 |
| Spatio | Distance Calculation | 100000 | 122.51 | 0.01 | 0.09 | 288.89 | 0.21 |
| SpatiaLite | Data Ingestion | 100000 | 0.49 | 2028.99 | 100.22 | 325.26 | 665.05 |
| SpatiaLite | Distance Calculation | 100000 | 103.48 | 2.72 | 0.15 | 239.70 | 0.25 |
| SurrealDB | Data Ingestion | 100000 | 0.11 | 6841.11 | 104.89 | 358.81 | 3071.05 |
| SurrealDB | Distance Calculation | 100000 | 61.36 | 7.49 | 0.21 | 321.79 | 0.43 |
| PostGIS | Data Ingestion | 100000 | 0.05 | 21554.29 | 24.24 | 18.01 | 2108.25 |
| PostGIS | Distance Calculation | 100000 | 11.12 | 81.09 | 8.06 | 23.39 | 4.42 |
| Redis | Data Ingestion | 100000 | 1.52 | 637.05 | 26.60 | 24.44 | 68.98 |
| Redis | Distance Calculation | 100000 | 13.00 | 68.82 | 6.41 | 24.49 | 3.41 |
| Tile38 | Data Ingestion | 100000 | 0.05 | 21766.21 | 24.41 | 16.95 | 2140.22 |

## Key Insights

- Tile38 has the lowest average memory footprint across all operations
- Redis demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

