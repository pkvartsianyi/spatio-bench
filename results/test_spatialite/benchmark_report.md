# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:42.061696+00:00

## Configuration

- Dataset Sizes: [200]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: SpatiaLite

## Summary

- Total Benchmarks: 5
- Total Duration: 0.02s
- Overall Winner: **SpatiaLite**

### Winners by Operation

- **Distance Calculation**: SpatiaLite (318.32 throughput)
- **Nearest Neighbor**: SpatiaLite (335.27 throughput)
- **Data Ingestion**: SpatiaLite (152.16 throughput)
- **Spatial Indexing**: SpatiaLite (338.64 throughput)
- **Point-in-Polygon**: SpatiaLite (339.94 throughput)

## Detailed Results

+------------+----------------------+------+--------------+---------+-------+---------+
| System     | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Data Ingestion       | 200  | 152.16 ops/s | 0.12ms  | 0.0%  | 12.4 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Spatial Indexing     | 200  | 338.64 ops/s | 0.08ms  | 0.0%  | 12.8 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Point-in-Polygon     | 200  | 339.94 ops/s | 0.03ms  | 0.0%  | 13.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Nearest Neighbor     | 200  | 335.27 ops/s | 0.03ms  | 0.0%  | 13.1 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
| SpatiaLite | Distance Calculation | 200  | 318.32 ops/s | 0.00ms  | 0.0%  | 13.2 MB |
+------------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios


### Key Insights

- SpatiaLite has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

