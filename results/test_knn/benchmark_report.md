# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:42.823202+00:00

## Configuration

- Dataset Sizes: [150]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 0.08s
- Overall Winner: **SpatiaLite**

### Winners by Operation

- **Nearest Neighbor**: SpatiaLite (277.15 throughput)
- **Distance Calculation**: SpatiaLite (327.54 throughput)
- **Data Ingestion**: SpatiaLite (258.58 throughput)
- **Point-in-Polygon**: SpatiaLite (323.12 throughput)
- **Spatial Indexing**: Spatio (282.87 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Data Ingestion       | 150  | 221.94 ops/s | 1.02ms  | 0.0%  | 11.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Spatial Indexing     | 150  | 282.87 ops/s | 0.00ms  | 0.0%  | 12.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Point-in-Polygon     | 150  | 294.34 ops/s | 0.00ms  | 0.0%  | 12.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Nearest Neighbor     | 150  | 215.75 ops/s | 0.00ms  | 0.0%  | 12.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Distance Calculation | 150  | 284.26 ops/s | 0.00ms  | 0.0%  | 12.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 150  | 258.58 ops/s | 0.10ms  | 0.0%  | 13.5 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 150  | 267.29 ops/s | 0.11ms  | 0.0%  | 13.6 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 150  | 323.12 ops/s | 0.02ms  | 0.0%  | 13.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 150  | 277.15 ops/s | 0.03ms  | 0.0%  | 13.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 150  | 327.54 ops/s | 0.00ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Data Ingestion       | 150  | 52.68 ops/s  | 13.15ms | 0.0%  | 19.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Spatial Indexing     | 150  | 255.50 ops/s | 0.29ms  | 0.0%  | 21.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 150  | 154.43 ops/s | 0.27ms  | 0.0%  | 22.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 150  | 271.96 ops/s | 0.20ms  | 0.0%  | 23.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Distance Calculation | 150  | 83.02 ops/s  | 7.05ms  | 0.0%  | 23.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SpatiaLite: 0.89x
- Spatio/SurrealDB: 1.59x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

