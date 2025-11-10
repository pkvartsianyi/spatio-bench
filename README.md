# Spatio-Bench: Geospatial Database Performance Benchmark

A rigorous, reproducible benchmark framework for evaluating geospatial database performance across Spatio, SpatiaLite, and SurrealDB.

[![Rust](https://img.shields.io/badge/rust-1.90%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Overview

This benchmark suite provides comprehensive performance comparisons across three geospatial database systems:

- **[Spatio](https://github.com/pkvartsianyi/spatio)** - High-performance embedded spatio-temporal database
- **SpatiaLite** - SQLite with spatial extensions
- **SurrealDB** - Modern multi-model database with geo functions

### Features

- Reproducible: Fixed seeds, controlled environments, multiple runs with statistical analysis
- Comprehensive: Tests core operations across multiple dataset sizes
- Resource-Aware: Measures CPU, memory, throughput, and latency
- Production-Ready: Detailed reports in Markdown, JSON, CSV, and HTML formats
- Configurable: Flexible CLI for custom benchmark scenarios

## Benchmark Operations

The suite tests the following geospatial operations:

1. **Data Loading** - Time to queryability (ingestion + indexing combined)
2. **Point-in-Polygon** - Containment queries for complex polygons
3. **Distance Calculation** - Batch distance computations (Haversine/Geodesic)

Note: Data Loading combines insertion and index creation into a single metric, measuring total time until the database is ready for queries. This provides a fair comparison across systems with different indexing strategies (e.g., Spatio builds indexes incrementally during insertion, while others build explicitly afterward).

## Metrics Collected

For each operation, the benchmark captures:

| Metric | Description |
|--------|-------------|
| **Throughput** | Operations per second (ops/s) |
| **Latency** | Mean, StdDev, Min, Max, P50, P95, P99 (ms) |
| **CPU Usage** | Average and peak utilization (%) |
| **Memory** | Average and peak consumption (MB) |
| **Energy** | Total consumption in Joules (if available) |

All metrics are collected over 5 runs (after 1 warm-up) with mean and standard deviation reported.

## Quick Start

### Prerequisites

- Rust 1.90+ (`rustup update`)
- 4GB+ RAM recommended for large datasets

### Installation

```bash
git clone <repository-url>
cd spatio-bench
cargo build --release
```

### Run Default Benchmark

```bash
cargo run --release
```

This runs benchmarks with default settings:
- Dataset sizes: 10K, 100K, 1M features
- 5 runs per benchmark (+ 1 warmup)
- All systems (Spatio, SpatiaLite, SurrealDB)
- Results saved to `./results/`

## Using Justfile

This project includes a `justfile` for simplified workflow management. Install [just](https://github.com/casey/just):

```bash
# macOS
brew install just

# Linux
cargo install just
```

### Common Commands

```bash
# Show all available commands
just --list

# Run quick benchmark and visualize
just quick

# Run full benchmark and visualize
just bench-viz

# Run standard benchmark only
just bench

# Generate visualizations from existing results
just visualize

# View results in terminal
just results

# Open dashboard in browser
just dashboard

# Clean results
just clean-results
```

### Advanced Usage

```bash
# Custom dataset sizes
just bench-custom "5000,25000,50000" 10

# Run specific operation
just bench-operation "ingestion"

# Run specific system
just bench-system "spatio"

# Run all checks (format, lint, test)
just check
```

## Manual Usage

### Command Line Options

```bash
spatio-bench [OPTIONS]

Options:
  -s, --sizes <SIZES>           Dataset sizes (comma-separated)
                                [default: 10000,100000,1000000]
  -r, --runs <RUNS>            Number of benchmark runs [default: 5]
  -w, --warmup <WARMUP>        Number of warmup runs [default: 1]
  -o, --output <OUTPUT>        Output directory [default: results]
  -e, --energy                 Enable energy measurement (experimental)
      --systems <SYSTEMS>      Systems to test (spatio,spatialite,surrealdb)
      --operations <OPS>       Operations to test
  -v, --verbose                Verbose output
  -h, --help                   Print help
```

### Examples

#### Test Only Spatio with Custom Sizes
```bash
cargo run --release -- \
  --systems spatio \
  --sizes 1000,10000,50000 \
  --runs 10
```

#### Quick Test (Small Dataset)
```bash
cargo run --release -- \
  --sizes 1000 \
  --runs 3 \
  --warmup 0
```

#### Full Benchmark with Energy Measurement
```bash
cargo run --release -- \
  --sizes 10000,100000,1000000 \
  --runs 10 \
  --energy \
  --output results_$(date +%Y%m%d)
```

## Project Structure

```
spatio-bench/
├── src/
│   ├── lib.rs                 # Core library and benchmark runner
│   ├── main.rs                # CLI application
│   ├── data/                  # Dataset generation
│   ├── systems/               # System implementations
│   ├── metrics/               # Performance measurement
│   └── report/                # Result reporting
├── benches/                   # Criterion benchmarks
├── results/                   # Generated reports (gitignored)
├── Cargo.toml                 # Dependencies
└── README.md                  # This file
```

## Output Reports

The benchmark generates four report formats:

### 1. Markdown (`benchmark_report.md`)
Human-readable summary with tables and insights.

### 2. JSON (`benchmark_report.json`)
Machine-readable complete results with all metrics.

### 3. CSV (`benchmark_results.csv`)
Tabular data for spreadsheet analysis.

### 4. HTML (`benchmark_report.html`)
Styled web page with visualizations.

## Interactive Visualizations

The benchmark suite includes a visualization tool that generates comprehensive per-dataset results and interactive charts.

### Generate Charts

```bash
# Using justfile (recommended)
just visualize

# Or manually
cargo run --release --bin visualize
```

### Generated Charts

All charts are saved to `results/charts/` and include:

- **Dashboard** (`dashboard.html`) - Comprehensive per-dataset results with:
  - Per-Dataset Sections: Separate analysis for each dataset size
  - Quick Stats Cards: Best performers for each operation at each scale
  - Detailed Metrics Tables: Complete performance data (throughput, latency, CPU, memory, energy)
  - Winners Per Dataset: See which system excels at each scale
  - Link to Energy Dashboard

- **Energy Dashboard** (`energy.html`) - Dedicated energy analysis:
  - Overall energy efficiency comparison
  - Energy consumption by operation
  - Energy scaling across dataset sizes
  - Power consumption charts
  - Detailed efficiency tables per system/operation/dataset
  
- **Per-Operation Charts** - Individual scalability analysis:
  - `operation_data_ingestion.html`
  - `operation_point_in_polygon.html`
  - `operation_distance_calculation.html`

### Features

- Per-Dataset Results: See comprehensive metrics for each dataset size
- Energy Analysis: Dedicated dashboard for energy consumption and efficiency
- Interactive: Hover for details, zoom, pan, download as images
- Collapsible Tables: Expand detailed metrics on demand
- Scalability Views: See how each system performs from 10K to 1M+ records
- Color-Coded: Spatio (cyan), SpatiaLite (green), SurrealDB (orange)

### Quick Access

```bash
# Using justfile
just dashboard

# Or manually
open results/charts/dashboard.html
open results/charts/energy.html
```

## Dataset Generation

The benchmark generates synthetic geospatial data with configurable:

- **Distribution Types**: Uniform, Clustered, Grid
- **Feature Types**: Points, Polygons, LineStrings
- **Geographic Bounds**: Customizable regions (US, Europe, World, etc.)
- **Reproducibility**: Fixed random seeds for consistency

## Methodology

### Environment Setup
- Fixed hardware/VM configuration documented
- Isolated execution with process restarts between tests
- Cache clearing between major benchmark phases

### Data Generation
- Synthetic GeoJSON datasets: 10K, 100K, 1M features
- Geographic relevance (not clustered artificially)
- Reproducible with fixed seeds

### Query Standardization
- Functionally equivalent queries for each system
- Native query language for each database
- Spatial indexing enabled and used appropriately

### Statistical Rigor
- 5 runs per benchmark (after 1 warm-up)
- Mean and standard deviation reported
- Outlier detection and reporting

## Testing

Run unit tests:
```bash
cargo test
```

Run integration tests:
```bash
cargo test --release -- --ignored
```

Run benchmarks with Criterion:
```bash
cargo bench
```

## Implementation Details

### Spatio Implementation
- Uses native R-tree indexing
- Direct API calls without SQL overhead
- In-memory operation for maximum speed

### SpatiaLite Implementation
- B-tree indexes on lon/lat columns
- Ray-casting for point-in-polygon
- Manual Haversine distance calculations

### SurrealDB Implementation
- Native geo::point() and geo::polygon() functions
- DEFINE INDEX for spatial optimization
- SurrealQL for all queries

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- [Spatio](https://github.com/pkvartsianyi/spatio) - The primary system under test
- [geo-types](https://github.com/georust/geo) - Geospatial types and operations
- [SpatiaLite](https://www.gaia-gis.it/fossil/libspatialite/index) - SQLite spatial extension
- [SurrealDB](https://surrealdb.com/) - Modern multi-model database

## References

- [GeoJSON Specification](https://geojson.org/)
- [OGC Simple Features](https://www.ogc.org/standards/sfa)
- [R-tree Spatial Indexing](https://en.wikipedia.org/wiki/R-tree)
- [Haversine Formula](https://en.wikipedia.org/wiki/Haversine_formula)

## Troubleshooting

### Build Errors

**Issue**: SpatiaLite linking errors

**Solution**: Install SpatiaLite development libraries
```bash
# Ubuntu/Debian
sudo apt-get install libsqlite3-dev libspatialite-dev

# macOS
brew install spatialite-tools
```

**Issue**: Out of memory during large benchmarks

**Solution**: Reduce dataset sizes or increase system memory
```bash
cargo run --release -- --sizes 1000,10000
```

### Performance Issues

If benchmarks run slowly:
1. Ensure release mode: `cargo run --release`
2. Close other applications
3. Check CPU governor settings (Linux)
4. Verify no thermal throttling

## Benchmark Results

For published benchmark results and analysis, see the [results/](results/) directory after running benchmarks.