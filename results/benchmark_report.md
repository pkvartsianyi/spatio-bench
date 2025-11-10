# Benchmark Report

Generated: 2025-11-10T20:01:14.897073+00:00

## Configuration

- Dataset Sizes: [10000, 100000, 1000000]
- Number of Runs: 5
- Systems: ["Spatio", "SpatiaLite", "SurrealDB"]

## Summary

- Total Benchmarks: 27
- Total Duration: 612.06s
- Overall Winner: Spatio

### Winners by Operation

- **Point-in-Polygon**: Spatio (throughput: 278.54)
- **Data Ingestion**: Spatio (throughput: 15.17)
- **Distance Calculation**: Spatio (throughput: 321.71)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 10000 | 15.17 | 60.50 | 0.85 | 24.73 | 1.82 |
| Spatio | Point-in-Polygon | 10000 | 262.21 | 0.00 | 0.26 | 25.02 | 0.10 |
| Spatio | Distance Calculation | 10000 | 268.61 | 0.00 | 0.26 | 25.06 | 0.10 |
| SpatiaLite | Data Ingestion | 10000 | 5.07 | 191.90 | 56.30 | 57.06 | 38.26 |
| SpatiaLite | Point-in-Polygon | 10000 | 209.18 | 0.01 | 0.27 | 63.56 | 0.12 |
| SpatiaLite | Distance Calculation | 10000 | 170.98 | 0.83 | 0.30 | 63.99 | 0.15 |
| SurrealDB | Data Ingestion | 10000 | 1.27 | 621.91 | 90.08 | 100.74 | 233.15 |
| SurrealDB | Point-in-Polygon | 10000 | 260.79 | 0.05 | 0.23 | 110.17 | 0.10 |
| SurrealDB | Distance Calculation | 10000 | 176.52 | 2.44 | 0.23 | 110.44 | 0.15 |
| Spatio | Data Ingestion | 100000 | 1.38 | 706.96 | 82.37 | 197.93 | 197.77 |
| Spatio | Point-in-Polygon | 100000 | 278.54 | 0.00 | 0.25 | 197.95 | 0.09 |
| Spatio | Distance Calculation | 100000 | 265.41 | 0.01 | 0.27 | 197.95 | 0.10 |
| SpatiaLite | Data Ingestion | 100000 | 0.50 | 1992.16 | 81.01 | 223.23 | 536.66 |
| SpatiaLite | Point-in-Polygon | 100000 | 209.00 | 0.01 | 0.28 | 223.28 | 0.13 |
| SpatiaLite | Distance Calculation | 100000 | 139.01 | 2.53 | 0.31 | 223.47 | 0.19 |
| SurrealDB | Data Ingestion | 100000 | 0.13 | 6019.02 | 87.41 | 594.33 | 2288.86 |
| SurrealDB | Point-in-Polygon | 100000 | 246.18 | 0.05 | 0.28 | 604.09 | 0.11 |
| SurrealDB | Distance Calculation | 100000 | 93.29 | 7.03 | 0.42 | 604.14 | 0.29 |
| Spatio | Data Ingestion | 1000000 | 0.12 | 7971.46 | 80.29 | 1560.05 | 2195.32 |
| Spatio | Point-in-Polygon | 1000000 | 276.09 | 0.00 | 0.24 | 1308.45 | 0.10 |
| Spatio | Distance Calculation | 1000000 | 321.71 | 0.02 | 0.22 | 1309.06 | 0.09 |
| SpatiaLite | Data Ingestion | 1000000 | 0.05 | 21266.14 | 80.09 | 1524.85 | 5719.26 |
| SpatiaLite | Point-in-Polygon | 1000000 | 211.37 | 0.01 | 0.27 | 1528.11 | 0.14 |
| SpatiaLite | Distance Calculation | 1000000 | 79.85 | 7.87 | 0.37 | 1528.53 | 0.36 |
| SurrealDB | Data Ingestion | 1000000 | 0.01 | 59246.30 | 85.94 | 3041.76 | 23522.60 |
| SurrealDB | Point-in-Polygon | 1000000 | 271.10 | 0.04 | 0.23 | 2427.19 | 0.11 |
| SurrealDB | Distance Calculation | 1000000 | 39.93 | 21.38 | 0.73 | 2427.41 | 0.79 |

## Key Insights

- Spatio has the lowest average memory footprint across all operations
- Spatio demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

