# Benchmark Report

Generated: 2025-11-10T15:53:51.034481+00:00

## Configuration

- Dataset Sizes: [10000, 100000, 1000000]
- Number of Runs: 5
- Systems: ["Spatio", "SpatiaLite", "SurrealDB"]

## Summary

- Total Benchmarks: 27
- Total Duration: 1674.31s
- Overall Winner: Spatio

### Winners by Operation

- **Point-in-Polygon**: Spatio (throughput: 407.40)
- **Data Ingestion**: SpatiaLite (throughput: 40.50)
- **Distance Calculation**: Spatio (throughput: 410.86)

## Detailed Results

| System | Operation | Dataset Size | Throughput (ops/s) | Latency (ms) | CPU (%) | Memory (MB) | Energy (J) |
|--------|-----------|--------------|-------------------|--------------|---------|-------------|------------|
| Spatio | Data Ingestion | 10000 | 14.98 | 62.13 | 22.81 | 24.68 | 6.24 |
| Spatio | Point-in-Polygon | 10000 | 407.40 | 0.00 | 0.13 | 24.84 | 0.06 |
| Spatio | Distance Calculation | 10000 | 410.86 | 0.00 | 0.15 | 24.89 | 0.06 |
| SpatiaLite | Data Ingestion | 10000 | 40.50 | 22.03 | 0.40 | 27.63 | 0.65 |
| SpatiaLite | Point-in-Polygon | 10000 | 289.02 | 0.00 | 0.17 | 27.77 | 0.09 |
| SpatiaLite | Distance Calculation | 10000 | 366.84 | 0.00 | 0.15 | 27.78 | 0.07 |
| SurrealDB | Data Ingestion | 10000 | 0.35 | 2066.60 | 70.60 | 76.88 | 674.23 |
| SurrealDB | Point-in-Polygon | 10000 | 37.15 | 0.38 | 0.25 | 70.48 | 0.70 |
| SurrealDB | Distance Calculation | 10000 | 45.65 | 9.69 | 0.28 | 70.83 | 0.57 |
| Spatio | Data Ingestion | 100000 | 0.36 | 2637.16 | 66.24 | 175.62 | 614.45 |
| Spatio | Point-in-Polygon | 100000 | 121.05 | 0.00 | 0.21 | 174.36 | 0.21 |
| Spatio | Distance Calculation | 100000 | 109.38 | 0.02 | 0.21 | 174.98 | 0.24 |
| SpatiaLite | Data Ingestion | 100000 | 1.03 | 951.67 | 61.45 | 157.33 | 203.20 |
| SpatiaLite | Point-in-Polygon | 100000 | 81.10 | 0.03 | 0.20 | 146.77 | 0.32 |
| SpatiaLite | Distance Calculation | 100000 | 97.61 | 0.03 | 0.21 | 146.78 | 0.27 |
| SurrealDB | Data Ingestion | 100000 | 0.04 | 17322.63 | 69.97 | 335.57 | 5649.96 |
| SurrealDB | Point-in-Polygon | 100000 | 69.20 | 0.17 | 0.26 | 241.98 | 0.38 |
| SurrealDB | Distance Calculation | 100000 | 20.51 | 35.18 | 6.67 | 246.67 | 2.22 |
| Spatio | Data Ingestion | 1000000 | 0.03 | 28198.82 | 65.77 | 1182.86 | 6629.89 |
| Spatio | Point-in-Polygon | 1000000 | 68.39 | 0.00 | 0.19 | 1245.08 | 0.41 |
| Spatio | Distance Calculation | 1000000 | 63.43 | 0.06 | 0.15 | 1257.28 | 0.44 |
| SpatiaLite | Data Ingestion | 1000000 | 0.12 | 8273.37 | 65.17 | 889.48 | 1851.70 |
| SpatiaLite | Point-in-Polygon | 1000000 | 154.55 | 0.02 | 0.20 | 143.81 | 0.17 |
| SpatiaLite | Distance Calculation | 1000000 | 151.53 | 0.08 | 0.18 | 143.99 | 0.17 |
| SurrealDB | Data Ingestion | 1000000 | 0.00 | 176609.67 | 64.96 | 1264.82 | 59265.53 |
| SurrealDB | Point-in-Polygon | 1000000 | 228.37 | 0.07 | 0.25 | 550.55 | 0.12 |
| SurrealDB | Distance Calculation | 1000000 | 27.04 | 32.09 | 0.85 | 697.88 | 1.07 |

## Key Insights

- SpatiaLite has the lowest average memory footprint across all operations
- SpatiaLite demonstrates the most efficient CPU utilization
- All systems show consistent latency patterns across dataset sizes

