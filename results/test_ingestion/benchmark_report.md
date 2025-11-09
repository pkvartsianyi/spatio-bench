# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:42.299802+00:00

## Configuration

- Dataset Sizes: [150]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 0.07s
- Overall Winner: **SpatiaLite**

### Winners by Operation

- **Spatial Indexing**: SpatiaLite (298.48 throughput)
- **Data Ingestion**: SpatiaLite (330.97 throughput)
- **Nearest Neighbor**: SurrealDB (297.03 throughput)
- **Distance Calculation**: Spatio (323.70 throughput)
- **Point-in-Polygon**: SpatiaLite (312.31 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Data Ingestion       | 150  | 132.91 ops/s | 0.92ms  | 0.0%  | 11.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Spatial Indexing     | 150  | 242.66 ops/s | 0.00ms  | 0.0%  | 12.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Point-in-Polygon     | 150  | 286.50 ops/s | 0.00ms  | 0.0%  | 12.5 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Nearest Neighbor     | 150  | 263.44 ops/s | 0.00ms  | 0.0%  | 12.5 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Distance Calculation | 150  | 323.70 ops/s | 0.00ms  | 0.0%  | 12.6 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 150  | 330.97 ops/s | 0.09ms  | 0.0%  | 13.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 150  | 298.48 ops/s | 0.07ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 150  | 312.31 ops/s | 0.02ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 150  | 283.06 ops/s | 0.03ms  | 0.0%  | 13.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 150  | 295.18 ops/s | 0.01ms  | 0.0%  | 13.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Data Ingestion       | 150  | 91.14 ops/s  | 7.31ms  | 0.0%  | 19.0 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Spatial Indexing     | 150  | 279.85 ops/s | 0.24ms  | 0.0%  | 21.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 150  | 281.83 ops/s | 0.20ms  | 0.0%  | 22.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 150  | 297.03 ops/s | 0.11ms  | 0.0%  | 22.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Distance Calculation | 150  | 147.92 ops/s | 3.11ms  | 0.0%  | 22.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SurrealDB: 1.14x
- Spatio/SpatiaLite: 0.82x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SurrealDB demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

