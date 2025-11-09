# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:43.064886+00:00

## Configuration

- Dataset Sizes: [150]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 0.08s
- Overall Winner: **Spatio**

### Winners by Operation

- **Data Ingestion**: Spatio (201.33 throughput)
- **Spatial Indexing**: Spatio (264.76 throughput)
- **Distance Calculation**: Spatio (343.89 throughput)
- **Nearest Neighbor**: Spatio (310.02 throughput)
- **Point-in-Polygon**: Spatio (282.17 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Data Ingestion       | 150  | 201.33 ops/s | 1.05ms  | 0.0%  | 11.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Spatial Indexing     | 150  | 264.76 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Point-in-Polygon     | 150  | 282.17 ops/s | 0.00ms  | 0.0%  | 12.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Nearest Neighbor     | 150  | 310.02 ops/s | 0.00ms  | 0.0%  | 12.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Distance Calculation | 150  | 343.89 ops/s | 0.00ms  | 0.0%  | 12.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 150  | 151.63 ops/s | 0.10ms  | 0.0%  | 13.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 150  | 165.81 ops/s | 0.11ms  | 0.0%  | 13.6 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 150  | 228.64 ops/s | 0.05ms  | 0.0%  | 13.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 150  | 272.66 ops/s | 0.05ms  | 0.0%  | 13.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 150  | 211.65 ops/s | 0.00ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Data Ingestion       | 150  | 61.36 ops/s  | 8.73ms  | 0.0%  | 19.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Spatial Indexing     | 150  | 256.19 ops/s | 0.27ms  | 0.0%  | 21.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 150  | 111.90 ops/s | 0.35ms  | 0.0%  | 22.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 150  | 291.08 ops/s | 0.16ms  | 0.0%  | 22.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Distance Calculation | 150  | 149.56 ops/s | 3.70ms  | 0.0%  | 23.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SurrealDB: 1.61x
- Spatio/SpatiaLite: 1.36x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SurrealDB demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

