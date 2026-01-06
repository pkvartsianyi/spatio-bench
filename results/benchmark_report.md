# Benchmark Report

Generated: 2025-12-08T17:05:15.379066+00:00

## Configuration

- Dataset Sizes: [500]
- Number of Runs: 1
- Systems: ["Spatio", "SpatiaLite", "SurrealDB", "PostGIS", "Redis", "Tile38"]

## Summary

- Total Benchmarks: 11
- Total Duration: 0.39s
- Overall Winner: Spatio

### Winners by Operation

- **Data Ingestion**: Spatio (throughput: 104.86)
- **Distance Calculation**: Spatio (throughput: 166.16)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 500 | 104.86 | 3.35 | 0.13 | 12.64 | 0.05 |
| Spatio | Distance Calculation | 500 | 166.16 | 0.00 | 0.08 | 12.91 | 0.03 |
| SpatiaLite | Data Ingestion | 500 | 58.31 | 10.80 | 0.22 | 43.23 | 0.09 |
| SpatiaLite | Distance Calculation | 500 | 138.72 | 0.21 | 0.11 | 50.38 | 0.04 |
| SurrealDB | Data Ingestion | 500 | 25.53 | 32.42 | 0.69 | 53.17 | 0.21 |
| SurrealDB | Distance Calculation | 500 | 120.37 | 0.56 | 0.10 | 53.62 | 0.04 |
| PostGIS | Data Ingestion | 500 | 7.80 | 119.86 | 0.43 | 54.19 | 0.68 |
| PostGIS | Distance Calculation | 500 | 57.54 | 9.94 | 0.11 | 54.38 | 0.09 |
| Redis | Data Ingestion | 500 | 50.10 | 5.22 | 0.13 | 54.64 | 0.10 |
| Redis | Distance Calculation | 500 | 67.28 | 6.63 | 0.13 | 54.73 | 0.08 |
| Tile38 | Data Ingestion | 500 | 8.23 | 113.67 | 0.40 | 54.73 | 0.64 |

## Key Insights

- Spatio has the lowest average memory footprint across all operations
- Spatio demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

