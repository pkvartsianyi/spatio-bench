# Benchmark Report

Generated: 2025-11-10T22:49:31.751545+00:00

## Configuration

- Dataset Sizes: [10000, 100000, 1000000]
- Number of Runs: 5
- Systems: ["Spatio", "SpatiaLite", "SurrealDB"]

## Summary

- Total Benchmarks: 18
- Total Duration: 1000.34s
- Overall Winner: Spatio

### Winners by Operation

- **Data Ingestion**: Spatio (throughput: 14.81)
- **Distance Calculation**: Spatio (throughput: 260.22)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 10000 | 14.81 | 60.75 | 21.60 | 25.12 | 6.07 |
| Spatio | Distance Calculation | 10000 | 260.22 | 0.00 | 0.23 | 26.00 | 0.10 |
| SpatiaLite | Data Ingestion | 10000 | 5.05 | 192.80 | 76.02 | 57.39 | 50.15 |
| SpatiaLite | Distance Calculation | 10000 | 175.81 | 0.80 | 0.31 | 63.48 | 0.15 |
| SurrealDB | Data Ingestion | 10000 | 0.47 | 1487.51 | 81.83 | 84.92 | 573.00 |
| SurrealDB | Distance Calculation | 10000 | 49.26 | 8.66 | 0.43 | 97.17 | 0.54 |
| Spatio | Data Ingestion | 100000 | 0.41 | 2363.30 | 76.25 | 188.94 | 624.88 |
| Spatio | Distance Calculation | 100000 | 114.82 | 0.02 | 0.27 | 185.01 | 0.23 |
| SpatiaLite | Data Ingestion | 100000 | 0.14 | 7293.95 | 73.52 | 137.04 | 1799.26 |
| SpatiaLite | Distance Calculation | 100000 | 45.60 | 8.36 | 0.40 | 87.55 | 0.58 |
| SurrealDB | Data Ingestion | 100000 | 0.04 | 16701.65 | 78.34 | 372.07 | 6007.85 |
| SurrealDB | Distance Calculation | 100000 | 29.53 | 23.26 | 0.70 | 277.34 | 0.93 |
| Spatio | Data Ingestion | 1000000 | 0.03 | 31173.57 | 74.22 | 1019.00 | 8223.44 |
| Spatio | Distance Calculation | 1000000 | 126.83 | 0.08 | 0.24 | 1020.30 | 0.22 |
| SpatiaLite | Data Ingestion | 1000000 | 0.02 | 46650.89 | 77.09 | 280.49 | 12001.38 |
| SpatiaLite | Distance Calculation | 1000000 | 77.63 | 8.10 | 0.38 | 256.12 | 0.34 |
| SurrealDB | Data Ingestion | 1000000 | 0.01 | 61733.73 | 84.62 | 2243.59 | 24175.35 |
| SurrealDB | Distance Calculation | 1000000 | 39.08 | 21.78 | 0.77 | 1562.38 | 0.77 |

## Key Insights

- SpatiaLite has the lowest average memory footprint across all operations
- Spatio demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

