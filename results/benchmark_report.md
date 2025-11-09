# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:47:07.074494+00:00

## Configuration

- Dataset Sizes: [2000]
- Number of Runs: 2
- Warmup Runs: 1
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 0.33s
- Overall Winner: **SpatiaLite**

### Winners by Operation

- **Data Ingestion**: SpatiaLite (237.05 throughput)
- **Point-in-Polygon**: Spatio (328.50 throughput)
- **Spatial Indexing**: SurrealDB (325.37 throughput)
- **Nearest Neighbor**: SpatiaLite (326.90 throughput)
- **Distance Calculation**: Spatio (294.53 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Data Ingestion       | 2000 | 50.08 ops/s  | 15.42ms | 0.3%  | 14.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Spatial Indexing     | 2000 | 273.32 ops/s | 0.00ms  | 0.2%  | 14.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Point-in-Polygon     | 2000 | 328.50 ops/s | 0.00ms  | 0.1%  | 14.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Nearest Neighbor     | 2000 | 308.64 ops/s | 0.00ms  | 0.1%  | 14.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| Spatio     | Distance Calculation | 2000 | 294.53 ops/s | 0.00ms  | 0.1%  | 14.5 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 2000 | 237.05 ops/s | 0.64ms  | 0.2%  | 15.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 2000 | 297.59 ops/s | 0.05ms  | 0.1%  | 15.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 2000 | 290.90 ops/s | 0.01ms  | 0.1%  | 15.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 2000 | 326.90 ops/s | 0.02ms  | 0.1%  | 15.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 2000 | 286.64 ops/s | 0.00ms  | 0.2%  | 15.9 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Data Ingestion       | 2000 | 10.17 ops/s  | 85.62ms | 34.4% | 26.6 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Spatial Indexing     | 2000 | 325.37 ops/s | 0.07ms  | 0.2%  | 27.7 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 2000 | 273.70 ops/s | 0.11ms  | 0.2%  | 28.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 2000 | 279.16 ops/s | 0.07ms  | 0.1%  | 28.3 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB  | Distance Calculation | 2000 | 156.86 ops/s | 3.13ms  | 0.2%  | 28.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SpatiaLite: 0.87x
- Spatio/SurrealDB: 1.20x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

