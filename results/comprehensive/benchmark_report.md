# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:45.225787+00:00

## Configuration

- Dataset Sizes: [5000]
- Number of Runs: 3
- Warmup Runs: 1
- KNN K: 10
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 15
- Total Duration: 1.07s
- Overall Winner: **SpatiaLite**

### Winners by Operation

- **Data Ingestion**: SpatiaLite (224.49 throughput)
- **Spatial Indexing**: SpatiaLite (365.26 throughput)
- **Distance Calculation**: SpatiaLite (374.58 throughput)
- **Nearest Neighbor**: Spatio (391.29 throughput)
- **Point-in-Polygon**: Spatio (382.36 throughput)

## Detailed Results

+------------+----------------------+------+--------------+----------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency  | CPU % | Memory  |
+------------+----------------------+------+--------------+----------+-------+---------+
| Spatio     | Data Ingestion       | 5000 | 30.01 ops/s  | 29.92ms  | 0.4%  | 18.3 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| Spatio     | Spatial Indexing     | 5000 | 348.12 ops/s | 0.00ms   | 0.2%  | 18.7 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| Spatio     | Point-in-Polygon     | 5000 | 382.36 ops/s | 0.00ms   | 0.1%  | 19.0 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| Spatio     | Nearest Neighbor     | 5000 | 391.29 ops/s | 0.00ms   | 0.1%  | 19.0 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| Spatio     | Distance Calculation | 5000 | 330.88 ops/s | 0.00ms   | 0.1%  | 19.1 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SpatiaLite | Data Ingestion       | 5000 | 224.49 ops/s | 1.54ms   | 0.2%  | 20.4 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SpatiaLite | Spatial Indexing     | 5000 | 365.26 ops/s | 0.05ms   | 0.1%  | 20.5 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 5000 | 364.21 ops/s | 0.01ms   | 0.2%  | 20.5 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 5000 | 381.32 ops/s | 0.01ms   | 0.1%  | 20.6 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SpatiaLite | Distance Calculation | 5000 | 374.58 ops/s | 0.00ms   | 0.1%  | 20.6 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SurrealDB  | Data Ingestion       | 5000 | 3.56 ops/s   | 247.30ms | 78.6% | 34.7 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SurrealDB  | Spatial Indexing     | 5000 | 329.00 ops/s | 0.06ms   | 0.1%  | 35.6 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 5000 | 339.86 ops/s | 0.09ms   | 0.1%  | 36.1 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SurrealDB  | Nearest Neighbor     | 5000 | 244.68 ops/s | 0.10ms   | 0.1%  | 36.1 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
| SurrealDB  | Distance Calculation | 5000 | 167.34 ops/s | 2.98ms   | 0.2%  | 36.4 MB |
+------------+----------------------+------+--------------+----------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SpatiaLite: 0.87x
- Spatio/SurrealDB: 1.37x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

