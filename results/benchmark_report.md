# Benchmark Report

Generated: 2025-11-10T20:59:48.549984+00:00

## Configuration

- Dataset Sizes: [1000]
- Number of Runs: 1
- Systems: ["Spatio", "SpatiaLite"]

## Summary

- Total Benchmarks: 4
- Total Duration: 0.04s
- Overall Winner: Spatio

### Winners by Operation

- **Data Ingestion**: Spatio (throughput: 86.50)
- **Distance Calculation**: Spatio (throughput: 301.35)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 1000 | 86.50 | 6.64 | 0.00 | 13.11 | 0.06 |
| Spatio | Distance Calculation | 1000 | 301.35 | 0.00 | 0.00 | 13.36 | 0.02 |
| SpatiaLite | Data Ingestion | 1000 | 43.61 | 18.90 | 0.00 | 43.56 | 0.12 |
| SpatiaLite | Distance Calculation | 1000 | 216.18 | 0.27 | 0.00 | 45.58 | 0.02 |

## Key Insights

- Spatio has the lowest average memory footprint across all operations
- Spatio demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

