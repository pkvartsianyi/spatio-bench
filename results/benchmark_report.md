# Benchmark Report

Generated: 2025-11-10T19:15:13.619023+00:00

## Configuration

- Dataset Sizes: [1000]
- Number of Runs: 1
- Systems: ["Spatio", "SurrealDB"]

## Summary

- Total Benchmarks: 6
- Total Duration: 0.08s
- Overall Winner: Spatio

### Winners by Operation

- **Distance Calculation**: Spatio (throughput: 246.56)
- **Point-in-Polygon**: Spatio (throughput: 248.99)
- **Data Ingestion**: Spatio (throughput: 103.89)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 1000 | 103.89 | 5.41 | 0.00 | 13.14 | 0.05 |
| Spatio | Point-in-Polygon | 1000 | 248.99 | 0.00 | 0.00 | 13.44 | 0.02 |
| Spatio | Distance Calculation | 1000 | 246.56 | 0.00 | 0.00 | 13.52 | 0.02 |
| SurrealDB | Data Ingestion | 1000 | 17.96 | 51.71 | 0.00 | 26.02 | 0.28 |
| SurrealDB | Point-in-Polygon | 1000 | 200.59 | 0.06 | 0.00 | 26.92 | 0.02 |
| SurrealDB | Distance Calculation | 1000 | 218.84 | 1.07 | 0.00 | 27.48 | 0.02 |

## Key Insights

- Spatio has the lowest average memory footprint across all operations
- Spatio demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

