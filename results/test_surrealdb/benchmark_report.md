# Geospatial Performance Benchmark Report

Generated: 2025-11-09T16:54:42.157354+00:00

## Configuration

- Dataset Sizes: [200]
- Number of Runs: 1
- Warmup Runs: 0
- KNN K: 10
- Systems Tested: SurrealDB

## Summary

- Total Benchmarks: 5
- Total Duration: 0.05s
- Overall Winner: **SurrealDB**

### Winners by Operation

- **Spatial Indexing**: SurrealDB (241.97 throughput)
- **Data Ingestion**: SurrealDB (39.23 throughput)
- **Nearest Neighbor**: SurrealDB (245.30 throughput)
- **Distance Calculation**: SurrealDB (94.42 throughput)
- **Point-in-Polygon**: SurrealDB (268.90 throughput)

## Detailed Results

+-----------+----------------------+------+--------------+---------+-------+---------+
| System    | Operation            | Size | Throughput   | Latency | CPU % | Memory  |
+-----------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB | Data Ingestion       | 200  | 39.23 ops/s  | 20.88ms | 0.0%  | 16.9 MB |
+-----------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB | Spatial Indexing     | 200  | 241.97 ops/s | 0.34ms  | 0.0%  | 20.3 MB |
+-----------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB | Point-in-Polygon     | 200  | 268.90 ops/s | 0.22ms  | 0.0%  | 21.1 MB |
+-----------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB | Nearest Neighbor     | 200  | 245.30 ops/s | 0.25ms  | 0.0%  | 21.7 MB |
+-----------+----------------------+------+--------------+---------+-------+---------+
| SurrealDB | Distance Calculation | 200  | 94.42 ops/s  | 6.22ms  | 0.0%  | 21.8 MB |
+-----------+----------------------+------+--------------+---------+-------+---------+
## Comparative Analysis

### Performance Ratios


### Key Insights

- SurrealDB has the lowest average memory footprint across all operations
- SurrealDB demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

### Recommendations

- For high-throughput applications, consider the system with best ops/sec metrics
- For memory-constrained environments, prioritize systems with lower memory footprint
- Consider latency P95/P99 values for user-facing applications requiring predictable performance

