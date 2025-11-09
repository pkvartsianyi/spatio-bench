# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:42.449302+00:00

## Configuration

- Dataset Sizes: [150]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 0.07s
- Overall Winner: **Spatio**

### Winners by Operation

- **Point-in-Polygon**: SpatiaLite (312.96 throughput)
- **Nearest Neighbor**: Spatio (329.90 throughput)
- **Distance Calculation**: Spatio (321.08 throughput)
- **Data Ingestion**: SpatiaLite (324.66 throughput)
- **Spatial Indexing**: Spatio (334.15 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Data Ingestion       | 150  | 258.96 ops/s | 0.99ms  | 0.0%  | 11.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Spatial Indexing     | 150  | 334.15 ops/s | 0.00ms  | 0.0%  | 11.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Point-in-Polygon     | 150  | 302.77 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Nearest Neighbor     | 150  | 329.90 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Distance Calculation | 150  | 321.08 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 150  | 324.66 ops/s | 0.09ms  | 0.0%  | 13.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 150  | 291.70 ops/s | 0.08ms  | 0.0%  | 13.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 150  | 312.96 ops/s | 0.03ms  | 0.0%  | 13.5 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 150  | 292.10 ops/s | 0.05ms  | 0.0%  | 13.5 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 150  | 303.95 ops/s | 0.00ms  | 0.0%  | 13.5 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Data Ingestion       | 150  | 78.62 ops/s  | 9.11ms  | 0.0%  | 18.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Spatial Indexing     | 150  | 245.62 ops/s | 0.37ms  | 0.0%  | 21.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 150  | 267.92 ops/s | 0.21ms  | 0.0%  | 22.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 150  | 232.75 ops/s | 0.19ms  | 0.0%  | 22.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Distance Calculation | 150  | 95.37 ops/s  | 6.16ms  | 0.0%  | 22.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SurrealDB: 1.68x
- Spatio/SpatiaLite: 1.01x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

