# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:42.016111+00:00

## Configuration

- Dataset Sizes: [200]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: Spatio

## Summary

- Total Benchmarks: 5
- Total Duration: 0.02s
- Overall Winner: **Spatio**

### Winners by Operation

- **Spatial Indexing**: Spatio (297.81 throughput)
- **Point-in-Polygon**: Spatio (339.09 throughput)
- **Data Ingestion**: Spatio (227.27 throughput)
- **Distance Calculation**: Spatio (300.24 throughput)
- **Nearest Neighbor**: Spatio (347.84 throughput)

## Detailed Results

+--------+----------------------+------+--------------+---------+-------+---------+
| System | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+--------+----------------------+------+--------------+---------+-------+---------+
| Spatio | Data Ingestion       | 200  | 227.27 ops/s | 1.17ms  | 0.0%  | 11.4 MB |
+--------+----------------------+------+--------------+---------+-------+---------+
| Spatio | Spatial Indexing     | 200  | 297.81 ops/s | 0.00ms  | 0.0%  | 12.1 MB |
+--------+----------------------+------+--------------+---------+-------+---------+
| Spatio | Point-in-Polygon     | 200  | 339.09 ops/s | 0.00ms  | 0.0%  | 12.3 MB |
+--------+----------------------+------+--------------+---------+-------+---------+
| Spatio | Nearest Neighbor     | 200  | 347.84 ops/s | 0.00ms  | 0.0%  | 12.4 MB |
+--------+----------------------+------+--------------+---------+-------+---------+
| Spatio | Distance Calculation | 200  | 300.24 ops/s | 0.00ms  | 0.0%  | 12.4 MB |
+--------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios


### Key Insights

- Spatio has the lowest average memory footprint across all operations
- Spatio demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

