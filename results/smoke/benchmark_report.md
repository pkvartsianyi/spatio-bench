# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:41.965938+00:00

## Configuration

- Dataset Sizes: [100]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 0.06s
- Overall Winner: **Spatio**

### Winners by Operation

- **Nearest Neighbor**: Spatio (403.93 throughput)
- **Distance Calculation**: Spatio (327.32 throughput)
- **Data Ingestion**: SpatiaLite (299.42 throughput)
- **Spatial Indexing**: Spatio (342.47 throughput)
- **Point-in-Polygon**: Spatio (348.15 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Data Ingestion       | 100  | 179.08 ops/s | 0.66ms  | 0.0%  | 11.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Spatial Indexing     | 100  | 342.47 ops/s | 0.00ms  | 0.0%  | 12.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Point-in-Polygon     | 100  | 348.15 ops/s | 0.02ms  | 0.0%  | 12.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Nearest Neighbor     | 100  | 403.93 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Distance Calculation | 100  | 327.32 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 100  | 299.42 ops/s | 0.09ms  | 0.0%  | 13.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 100  | 270.39 ops/s | 0.12ms  | 0.0%  | 13.6 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 100  | 304.26 ops/s | 0.03ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 100  | 297.49 ops/s | 0.06ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 100  | 316.46 ops/s | 0.00ms  | 0.0%  | 13.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Data Ingestion       | 100  | 92.19 ops/s  | 7.45ms  | 0.0%  | 19.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Spatial Indexing     | 100  | 238.93 ops/s | 0.71ms  | 0.0%  | 21.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 100  | 249.04 ops/s | 0.66ms  | 0.0%  | 22.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 100  | 293.66 ops/s | 0.17ms  | 0.0%  | 23.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Distance Calculation | 100  | 140.39 ops/s | 3.32ms  | 0.0%  | 23.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SpatiaLite: 1.08x
- Spatio/SurrealDB: 1.58x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- Spatio demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

