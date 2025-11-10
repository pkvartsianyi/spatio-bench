# Per-Dataset Results Visualization

## Overview

The Spatio-Bench dashboard now displays **comprehensive results per dataset size** instead of averaged/aggregated metrics. This provides a detailed breakdown of how each system performs at each scale.

## What Changed

### Before
- Dashboard showed averaged metrics across all dataset sizes
- Single "winner" cards showing overall best performers
- Limited visibility into per-dataset performance differences

### After
- Dashboard shows separate sections for each dataset size (10K, 100K, 1M, etc.)
- Per-dataset winners and metrics for each operation
- Collapsible detailed tables showing all metrics for each system/operation combination
- Clear visibility into how performance scales with data size

## Dashboard Structure

### 1. Overview Section
At the top, a summary banner shows:
- All dataset sizes tested
- Systems benchmarked
- Operations measured

### 2. Per-Dataset Sections
For each dataset size, you'll see:

#### Quick Stats Cards
- **⚡ Fastest Ingestion**: Best system for data ingestion at this size
- **🗂️ Best Indexing**: Best system for spatial indexing at this size
- **📍 Best Point-in-Polygon**: Best query performance for PIP operations
- **📏 Best Distance Calc**: Best performance for distance calculations
- **💾 Lowest Memory**: System with lowest average memory usage

#### Detailed Metrics Table (Collapsible)
A comprehensive table showing all metrics for every system and operation:
- **Throughput** (ops/s)
- **Latency** (mean, P95, P99)
- **CPU Usage** (average and peak)
- **Memory Usage** (average and peak)

### 3. Performance Trends
Links to per-operation charts showing how each system scales across all dataset sizes.

## Key Benefits

### 1. **Granular Analysis**
See exactly how each system performs at each scale, not just averages.

### 2. **Scale-Dependent Insights**
Identify systems that:
- Excel at small datasets but struggle with large ones
- Have consistent performance across scales
- Show non-linear scaling characteristics

### 3. **Operation-Specific Winners**
Different systems may excel at different operations and scales. The per-dataset view makes this clear.

### 4. **Complete Metrics**
All benchmark metrics (latency percentiles, CPU, memory) are available per dataset/system/operation.

## How to Use

### Viewing the Dashboard

1. Generate visualizations:
   ```bash
   cargo run --release --bin visualize
   ```

2. Start the server:
   ```bash
   just serve
   # or
   ./target/release/visualize serve
   ```

3. Open in browser:
   ```
   http://localhost:8000/
   ```

### Interpreting Results

#### Quick Comparison
Use the mini-cards to quickly identify winners at each scale.

#### Detailed Analysis
Click "Show/Hide Detailed Metrics" to expand the full table and compare:
- Latency distributions (P95, P99 reveal tail latencies)
- Resource usage patterns
- Performance across all operations

#### Scaling Trends
Click operation links to see how throughput changes across dataset sizes.

## Implementation Details

### Data Structures

**`DatasetAnalysis`**: Contains analysis for a single dataset size
- Dataset size and formatted label
- Best performers per operation
- All detailed metrics in `operation_results`

**`OperationResult`**: Individual result for one system/operation/dataset combination
- All performance metrics
- Resource usage statistics

### Analysis Functions

**`analyze_per_dataset()`**: Main analysis function
- Groups results by dataset size
- Finds best performers per operation per dataset
- Calculates memory averages per system
- Returns structured data for template rendering

### Template Features

**Dashboard Template**: `templates/dashboard.html.tera`
- Loops through `per_dataset_analyses`
- Renders mini-cards with winners
- Generates collapsible tables with all metrics
- JavaScript for interactive expand/collapse

## Example Output

### Dataset: 10K Records

**Quick Stats:**
- Fastest Ingestion: SpatiaLite (12.85 ops/s)
- Best Indexing: SurrealDB (102.5 ops/s)
- Best Point-in-Polygon: SurrealDB (101.01 ops/s)
- Best Distance Calc: SpatiaLite (121.23 ops/s)
- Lowest Memory: Spatio (23.4 MB avg)

**Detailed Table:**
| Operation | System | Throughput | Latency | P95 | P99 | CPU Avg | CPU Peak | Memory Avg | Memory Peak |
|-----------|--------|------------|---------|-----|-----|---------|----------|------------|-------------|
| Data Ingestion | SpatiaLite | 12.85 | 58.09 | 65.71 | 66.91 | 0.7% | 1% | 24.8 MB | 24.9 MB |
| Data Ingestion | Spatio | 3.82 | 242.06 | 343.37 | 365.35 | 62.3% | 95.7% | 24.5 MB | 24.6 MB |
| ... | ... | ... | ... | ... | ... | ... | ... | ... | ... |

## Future Enhancements

Potential improvements:
- Highlight best values in each row/column
- Add visual indicators (bars, sparklines) in tables
- Export per-dataset results to CSV/JSON
- Add filtering/sorting to tables
- Side-by-side dataset comparisons
- Color-coded performance tiers (good/medium/poor)

## Related Files

- `src/bin/visualize.rs`: Visualization generation logic
- `templates/dashboard.html.tera`: Main dashboard template
- `templates/operation.html.tera`: Per-operation chart pages
- `results/benchmark_results.csv`: Source data
- `results/charts/data.json`: JSON data for charts