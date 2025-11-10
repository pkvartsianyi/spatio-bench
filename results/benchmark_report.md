# Geospatial Performance Benchmark Report

Generated: 2025-11-10T13:44:05.050476+00:00

## Configuration

- Dataset Sizes: [10000]
- Number of Runs: 2
- Warmup Runs: 0
- Systems Tested: Spatio, SpatiaLite, SurrealDB

## Summary

- Total Benchmarks: 9
- Total Duration: 1.80s
- Overall Winner: **Spatio**

### Winners by Operation

- **Data Ingestion**: SpatiaLite (36.82 throughput)
- **Distance Calculation**: Spatio (295.66 throughput)
- **Point-in-Polygon**: Spatio (296.77 throughput)

## Detailed Results

+------------+----------------------+-------+--------------+----------+-------+---------+
| System     | Operation            | Size  | Throughput   | Latency  | CPU % | Memory  |
+------------+----------------------+-------+--------------+----------+-------+---------+
| Spatio     | Data Ingestion       | 10000 | 14.41 ops/s  | 63.70ms  | 0.6%  | 18.4 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| Spatio     | Point-in-Polygon     | 10000 | 296.77 ops/s | 0.00ms   | 0.1%  | 25.3 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| Spatio     | Distance Calculation | 10000 | 295.66 ops/s | 0.00ms   | 0.1%  | 25.4 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| SpatiaLite | Data Ingestion       | 10000 | 36.82 ops/s  | 23.49ms  | 0.3%  | 27.4 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 10000 | 284.44 ops/s | 0.00ms   | 0.1%  | 28.3 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| SpatiaLite | Distance Calculation | 10000 | 268.88 ops/s | 0.00ms   | 0.2%  | 28.4 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| SurrealDB  | Data Ingestion       | 10000 | 1.28 ops/s   | 675.20ms | 55.1% | 52.2 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| SurrealDB  | Point-in-Polygon     | 10000 | 217.55 ops/s | 0.07ms   | 0.2%  | 70.9 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
| SurrealDB  | Distance Calculation | 10000 | 161.98 ops/s | 2.50ms   | 0.2%  | 71.3 MB |
+------------+----------------------+-------+--------------+----------+-------+---------+
## Comparative Analysis

### Performance Ratios

- Spatio/SpatiaLite: 1.03x
- Spatio/SurrealDB: 1.59x

### Key Insights

- Spatio has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

