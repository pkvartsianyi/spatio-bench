# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:42.651158+00:00

## Configuration

- Dataset Sizes: [150]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 0.09s
- Overall Winner: **SpatiaLite**

### Winners by Operation

- **Data Ingestion**: SpatiaLite (150.34 throughput)
- **Nearest Neighbor**: Spatio (326.75 throughput)
- **Point-in-Polygon**: SpatiaLite (314.45 throughput)
- **Spatial Indexing**: SpatiaLite (284.71 throughput)
- **Distance Calculation**: SpatiaLite (346.81 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Data Ingestion       | 150  | 85.39 ops/s  | 4.82ms  | 0.0%  | 11.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Spatial Indexing     | 150  | 186.34 ops/s | 0.00ms  | 0.0%  | 11.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Point-in-Polygon     | 150  | 183.45 ops/s | 0.00ms  | 0.0%  | 11.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Nearest Neighbor     | 150  | 326.75 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Distance Calculation | 150  | 152.34 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 150  | 150.34 ops/s | 0.15ms  | 0.0%  | 13.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 150  | 284.71 ops/s | 0.12ms  | 0.0%  | 13.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 150  | 314.45 ops/s | 0.03ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 150  | 142.58 ops/s | 0.12ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 150  | 346.81 ops/s | 0.00ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Data Ingestion       | 150  | 61.39 ops/s  | 9.63ms  | 0.0%  | 18.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Spatial Indexing     | 150  | 250.76 ops/s | 0.27ms  | 0.0%  | 21.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 150  | 283.04 ops/s | 0.19ms  | 0.0%  | 22.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 150  | 234.68 ops/s | 0.17ms  | 0.0%  | 23.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Distance Calculation | 150  | 139.14 ops/s | 3.81ms  | 0.0%  | 23.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SpatiaLite: 0.75x
- Spatio/SurrealDB: 0.96x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

