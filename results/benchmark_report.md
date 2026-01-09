# Benchmark Report

Generated: 2026-01-09T14:47:48.091176+00:00

## Configuration

- Dataset Sizes: [10000]
- Number of Runs: 2
- Systems: ["Redis"]

## Summary

- Total Benchmarks: 5
- Total Duration: 0.36s
- Overall Winner: Redis

### Winners by Operation

- **Radius Query**: Redis (throughput: 31.69)
- **Data Ingestion**: Redis (throughput: 20.53)
- **Update Geometry**: Redis (throughput: 30.55)
- **Insert (Single)**: Redis (throughput: 28.20)
- **Read by ID**: Redis (throughput: 30.20)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Redis | Data Ingestion | 10000 | 20.53 | 37.70 | 0.22 | 11.82 | 0.50 |
| Redis | Radius Query | 10000 | 31.69 | 1.32 | 0.23 | 12.48 | 0.32 |
| Redis | Insert (Single) | 10000 | 28.20 | 1.65 | 0.23 | 12.55 | 0.36 |
| Redis | Read by ID | 10000 | 30.20 | 1.04 | 0.23 | 12.56 | 0.34 |
| Redis | Update Geometry | 10000 | 30.55 | 1.97 | 0.23 | 12.58 | 0.34 |

## Key Insights

- Redis has the lowest average memory footprint across all operations
- Redis demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

