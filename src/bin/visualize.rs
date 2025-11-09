use charming::{
    component::{Axis, Grid, Legend, Title, Toolbox},
    element::{AxisType, Color, ItemStyle, Label, LineStyle, Tooltip, Trigger},
    series::{Bar, Line},
    Chart, HtmlRenderer,
};
use csv::ReaderBuilder;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct BenchmarkResult {
    #[serde(rename = "System")]
    system: String,
    #[serde(rename = "Operation")]
    operation: String,
    #[serde(rename = "Dataset Size")]
    dataset_size: usize,
    #[serde(rename = "Throughput (ops/s)")]
    throughput: f64,
    #[serde(rename = "Latency (ms)")]
    latency: f64,
    #[serde(rename = "Latency StdDev (ms)")]
    latency_stddev: f64,
    #[serde(rename = "Latency P95 (ms)")]
    latency_p95: f64,
    #[serde(rename = "Latency P99 (ms)")]
    latency_p99: f64,
    #[serde(rename = "CPU Avg (%)")]
    cpu_avg: f64,
    #[serde(rename = "CPU Peak (%)")]
    cpu_peak: f64,
    #[serde(rename = "Memory Avg (MB)")]
    memory_avg: f64,
    #[serde(rename = "Memory Peak (MB)")]
    memory_peak: f64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let csv_path = PathBuf::from("results/benchmark_results.csv");

    if !csv_path.exists() {
        eprintln!("Error: benchmark_results.csv not found in results/");
        eprintln!("Please run the benchmark first: cargo run --release");
        std::process::exit(1);
    }

    println!("📊 Loading benchmark results...");
    let results = load_results(&csv_path)?;
    println!("✓ Loaded {} results", results.len());

    let output_dir = PathBuf::from("results/charts");
    fs::create_dir_all(&output_dir)?;

    println!("\n🎨 Generating charts...");

    // 1. Throughput comparison by operation
    println!("  → Throughput comparison by operation");
    generate_throughput_chart(&results, &output_dir)?;

    // 2. Latency comparison
    println!("  → Latency comparison");
    generate_latency_chart(&results, &output_dir)?;

    // 3. Memory usage comparison
    println!("  → Memory usage comparison");
    generate_memory_chart(&results, &output_dir)?;

    // 4. CPU usage comparison
    println!("  → CPU usage comparison");
    generate_cpu_chart(&results, &output_dir)?;

    // 5. Scalability analysis
    println!("  → Scalability analysis");
    generate_scalability_chart(&results, &output_dir)?;

    // 6. Overall performance dashboard
    println!("  → Overall performance dashboard");
    generate_dashboard(&results, &output_dir)?;

    println!("\n✅ All charts generated successfully!");
    println!("📂 Output directory: {}", output_dir.display());
    println!("\n🌐 Open the following files in your browser:");
    println!("   • results/charts/dashboard.html (recommended)");
    println!("   • results/charts/throughput.html");
    println!("   • results/charts/latency.html");
    println!("   • results/charts/memory.html");
    println!("   • results/charts/cpu.html");
    println!("   • results/charts/scalability.html");

    Ok(())
}

fn load_results(path: &PathBuf) -> Result<Vec<BenchmarkResult>, Box<dyn std::error::Error>> {
    let mut reader = ReaderBuilder::new().from_path(path)?;
    let mut results = Vec::new();

    for result in reader.deserialize() {
        let record: BenchmarkResult = result?;
        results.push(record);
    }

    Ok(results)
}

fn generate_throughput_chart(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    let operations = vec![
        "Data Ingestion",
        "Spatial Indexing",
        "Point-in-Polygon",
        "Nearest Neighbor",
        "Distance Calculation",
    ];

    let systems = vec!["Spatio", "SpatiaLite", "SurrealDB"];
    let colors = vec!["#00D7FF", "#00FF87", "#FFAF00"];

    let dataset_size = 10000; // Focus on 10K dataset for clarity

    let mut series_data: HashMap<String, Vec<f64>> = HashMap::new();
    for system in &systems {
        series_data.insert(system.to_string(), Vec::new());
    }

    for op in &operations {
        for system in &systems {
            let throughput = results
                .iter()
                .find(|r| {
                    r.system == *system && r.operation == *op && r.dataset_size == dataset_size
                })
                .map(|r| r.throughput)
                .unwrap_or(0.0);
            series_data.get_mut(*system).unwrap().push(throughput);
        }
    }

    let chart = Chart::new()
        .title(
            Title::new()
                .text("Throughput Comparison by Operation (10K dataset)")
                .subtext("Higher is better")
                .left("center"),
        )
        .legend(Legend::new().top("bottom"))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .toolbox(Toolbox::new().show(true))
        .grid(
            Grid::new()
                .left("3%")
                .right("4%")
                .bottom("15%")
                .contain_label(true),
        )
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(operations.iter().map(|s| s.to_string()).collect()),
        )
        .y_axis(Axis::new().type_(AxisType::Value).name("ops/s"));

    let chart = systems
        .iter()
        .zip(colors.iter())
        .fold(chart, |chart, (system, color)| {
            chart.series(
                Bar::new()
                    .name(*system)
                    .data(series_data[*system].clone())
                    .item_style(ItemStyle::new().color(Color::Value(color.to_string())))
                    .label(Label::new().show(false)),
            )
        });

    let mut renderer = HtmlRenderer::new("Throughput Comparison", 1200, 600);
    renderer
        .save(&chart, output_dir.join("throughput.html"))
        .map_err(|e| format!("Failed to save chart: {:?}", e))?;

    Ok(())
}

fn generate_latency_chart(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    let operations = vec![
        "Data Ingestion",
        "Spatial Indexing",
        "Point-in-Polygon",
        "Nearest Neighbor",
        "Distance Calculation",
    ];

    let systems = vec!["Spatio", "SpatiaLite", "SurrealDB"];
    let colors = vec!["#00D7FF", "#00FF87", "#FFAF00"];

    let dataset_size = 10000;

    let mut series_data: HashMap<String, Vec<f64>> = HashMap::new();
    for system in &systems {
        series_data.insert(system.to_string(), Vec::new());
    }

    for op in &operations {
        for system in &systems {
            let latency = results
                .iter()
                .find(|r| {
                    r.system == *system && r.operation == *op && r.dataset_size == dataset_size
                })
                .map(|r| r.latency)
                .unwrap_or(0.0);
            series_data.get_mut(*system).unwrap().push(latency);
        }
    }

    let chart = Chart::new()
        .title(
            Title::new()
                .text("Latency Comparison by Operation (10K dataset)")
                .subtext("Lower is better")
                .left("center"),
        )
        .legend(Legend::new().top("bottom"))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .toolbox(Toolbox::new().show(true))
        .grid(
            Grid::new()
                .left("3%")
                .right("4%")
                .bottom("15%")
                .contain_label(true),
        )
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(operations.iter().map(|s| s.to_string()).collect()),
        )
        .y_axis(Axis::new().type_(AxisType::Value).name("ms"));

    let chart = systems
        .iter()
        .zip(colors.iter())
        .fold(chart, |chart, (system, color)| {
            chart.series(
                Bar::new()
                    .name(*system)
                    .data(series_data[*system].clone())
                    .item_style(ItemStyle::new().color(Color::Value(color.to_string())))
                    .label(Label::new().show(false)),
            )
        });

    let mut renderer = HtmlRenderer::new("Latency Comparison", 1200, 600);
    renderer
        .save(&chart, output_dir.join("latency.html"))
        .map_err(|e| format!("Failed to save chart: {:?}", e))?;

    Ok(())
}

fn generate_memory_chart(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    let dataset_sizes = vec![10000, 100000, 1000000];
    let systems = vec!["Spatio", "SpatiaLite", "SurrealDB"];
    let colors = vec!["#00D7FF", "#00FF87", "#FFAF00"];

    let operation = "Data Ingestion";

    let mut series_data: HashMap<String, Vec<f64>> = HashMap::new();
    for system in &systems {
        series_data.insert(system.to_string(), Vec::new());
    }

    for size in &dataset_sizes {
        for system in &systems {
            let memory = results
                .iter()
                .find(|r| {
                    r.system == *system && r.operation == operation && r.dataset_size == *size
                })
                .map(|r| r.memory_avg)
                .unwrap_or(0.0);
            series_data.get_mut(*system).unwrap().push(memory);
        }
    }

    let chart = Chart::new()
        .title(
            Title::new()
                .text("Memory Usage by Dataset Size (Data Ingestion)")
                .subtext("Lower is better")
                .left("center"),
        )
        .legend(Legend::new().top("bottom"))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .toolbox(Toolbox::new().show(true))
        .grid(
            Grid::new()
                .left("3%")
                .right("4%")
                .bottom("15%")
                .contain_label(true),
        )
        .x_axis(Axis::new().type_(AxisType::Category).data(vec![
            "10K".to_string(),
            "100K".to_string(),
            "1M".to_string(),
        ]))
        .y_axis(Axis::new().type_(AxisType::Value).name("MB"));

    let chart = systems
        .iter()
        .zip(colors.iter())
        .fold(chart, |chart, (system, color)| {
            chart.series(
                Line::new()
                    .name(*system)
                    .data(series_data[*system].clone())
                    .item_style(ItemStyle::new().color(Color::Value(color.to_string())))
                    .line_style(LineStyle::new().width(3))
                    .smooth(true),
            )
        });

    let mut renderer = HtmlRenderer::new("Memory Usage", 1200, 600);
    renderer
        .save(&chart, output_dir.join("memory.html"))
        .map_err(|e| format!("Failed to save chart: {:?}", e))?;

    Ok(())
}

fn generate_cpu_chart(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    let operations = vec![
        "Data Ingestion",
        "Spatial Indexing",
        "Point-in-Polygon",
        "Nearest Neighbor",
        "Distance Calculation",
    ];

    let systems = vec!["Spatio", "SpatiaLite", "SurrealDB"];
    let colors = vec!["#00D7FF", "#00FF87", "#FFAF00"];

    let dataset_size = 10000;

    let mut series_data: HashMap<String, Vec<f64>> = HashMap::new();
    for system in &systems {
        series_data.insert(system.to_string(), Vec::new());
    }

    for op in &operations {
        for system in &systems {
            let cpu = results
                .iter()
                .find(|r| {
                    r.system == *system && r.operation == *op && r.dataset_size == dataset_size
                })
                .map(|r| r.cpu_avg)
                .unwrap_or(0.0);
            series_data.get_mut(*system).unwrap().push(cpu);
        }
    }

    let chart = Chart::new()
        .title(
            Title::new()
                .text("CPU Usage by Operation (10K dataset)")
                .subtext("Lower is better for efficiency")
                .left("center"),
        )
        .legend(Legend::new().top("bottom"))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .toolbox(Toolbox::new().show(true))
        .grid(
            Grid::new()
                .left("3%")
                .right("4%")
                .bottom("15%")
                .contain_label(true),
        )
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(operations.iter().map(|s| s.to_string()).collect()),
        )
        .y_axis(Axis::new().type_(AxisType::Value).name("%"));

    let chart = systems
        .iter()
        .zip(colors.iter())
        .fold(chart, |chart, (system, color)| {
            chart.series(
                Bar::new()
                    .name(*system)
                    .data(series_data[*system].clone())
                    .item_style(ItemStyle::new().color(Color::Value(color.to_string())))
                    .label(Label::new().show(false)),
            )
        });

    let mut renderer = HtmlRenderer::new("CPU Usage", 1200, 600);
    renderer
        .save(&chart, output_dir.join("cpu.html"))
        .map_err(|e| format!("Failed to save chart: {:?}", e))?;

    Ok(())
}

fn generate_scalability_chart(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    let dataset_sizes = vec![10000, 100000, 1000000];
    let systems = vec!["Spatio", "SpatiaLite", "SurrealDB"];
    let colors = vec!["#00D7FF", "#00FF87", "#FFAF00"];

    let operation = "Data Ingestion";

    let mut series_data: HashMap<String, Vec<f64>> = HashMap::new();
    for system in &systems {
        series_data.insert(system.to_string(), Vec::new());
    }

    for size in &dataset_sizes {
        for system in &systems {
            let throughput = results
                .iter()
                .find(|r| {
                    r.system == *system && r.operation == operation && r.dataset_size == *size
                })
                .map(|r| r.throughput)
                .unwrap_or(0.0);
            series_data.get_mut(*system).unwrap().push(throughput);
        }
    }

    let chart = Chart::new()
        .title(
            Title::new()
                .text("Ingestion Scalability: Throughput vs Dataset Size")
                .subtext("How systems scale with data volume")
                .left("center"),
        )
        .legend(Legend::new().top("bottom"))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .toolbox(Toolbox::new().show(true))
        .grid(
            Grid::new()
                .left("3%")
                .right("4%")
                .bottom("15%")
                .contain_label(true),
        )
        .x_axis(Axis::new().type_(AxisType::Category).data(vec![
            "10K".to_string(),
            "100K".to_string(),
            "1M".to_string(),
        ]))
        .y_axis(Axis::new().type_(AxisType::Value).name("ops/s"));

    let chart = systems
        .iter()
        .zip(colors.iter())
        .fold(chart, |chart, (system, color)| {
            chart.series(
                Line::new()
                    .name(*system)
                    .data(series_data[*system].clone())
                    .item_style(ItemStyle::new().color(Color::Value(color.to_string())))
                    .line_style(LineStyle::new().width(3))
                    .smooth(true),
            )
        });

    let mut renderer = HtmlRenderer::new("Scalability Analysis", 1200, 600);
    renderer
        .save(&chart, output_dir.join("scalability.html"))
        .map_err(|e| format!("Failed to save chart: {:?}", e))?;

    Ok(())
}

fn generate_dashboard(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    let html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Spatio-Bench Dashboard</title>
    <style>
        body {{
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            margin: 0;
            padding: 20px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: #333;
        }}
        .container {{
            max-width: 1400px;
            margin: 0 auto;
            background: white;
            border-radius: 10px;
            padding: 30px;
            box-shadow: 0 10px 40px rgba(0,0,0,0.3);
        }}
        h1 {{
            text-align: center;
            color: #667eea;
            margin-bottom: 10px;
        }}
        .subtitle {{
            text-align: center;
            color: #666;
            margin-bottom: 40px;
        }}
        .grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
            gap: 20px;
            margin-bottom: 40px;
        }}
        .card {{
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            border-radius: 8px;
            padding: 20px;
            color: white;
            box-shadow: 0 4px 6px rgba(0,0,0,0.1);
        }}
        .card h3 {{
            margin-top: 0;
            font-size: 16px;
            opacity: 0.9;
        }}
        .card .value {{
            font-size: 32px;
            font-weight: bold;
            margin: 10px 0;
        }}
        .card .label {{
            font-size: 14px;
            opacity: 0.8;
        }}
        .chart-links {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
            gap: 15px;
            margin-top: 30px;
        }}
        .chart-link {{
            display: block;
            padding: 20px;
            background: #f8f9fa;
            border-radius: 8px;
            text-decoration: none;
            color: #667eea;
            text-align: center;
            transition: all 0.3s;
            border: 2px solid #e0e0e0;
        }}
        .chart-link:hover {{
            background: #667eea;
            color: white;
            transform: translateY(-2px);
            box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
        }}
        .icon {{
            font-size: 32px;
            margin-bottom: 10px;
        }}
        .winner {{
            background: linear-gradient(135deg, #11998e 0%, #38ef7d 100%);
        }}
        .footer {{
            text-align: center;
            margin-top: 40px;
            padding-top: 20px;
            border-top: 1px solid #e0e0e0;
            color: #666;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>🗺️ Spatio-Bench Performance Dashboard</h1>
        <p class="subtitle">Comprehensive Geospatial Database Benchmarking Results</p>

        <div class="grid">
            <div class="card winner">
                <h3>🏆 Overall Winner</h3>
                <div class="value">{winner}</div>
                <div class="label">Best Average Performance</div>
            </div>

            <div class="card">
                <h3>⚡ Fastest Ingestion</h3>
                <div class="value">{fastest_ingestion}</div>
                <div class="label">{ingestion_rate} ops/s</div>
            </div>

            <div class="card">
                <h3>🎯 Best Query Performance</h3>
                <div class="value">{best_query}</div>
                <div class="label">{query_rate} ops/s avg</div>
            </div>

            <div class="card">
                <h3>💾 Lowest Memory</h3>
                <div class="value">{lowest_memory}</div>
                <div class="label">{memory_avg} MB avg</div>
            </div>
        </div>

        <h2 style="text-align: center; color: #667eea; margin-top: 40px;">📊 Detailed Charts</h2>

        <div class="chart-links">
            <a href="throughput.html" class="chart-link">
                <div class="icon">⚡</div>
                <strong>Throughput Analysis</strong><br>
                <small>Operations per second</small>
            </a>

            <a href="latency.html" class="chart-link">
                <div class="icon">⏱️</div>
                <strong>Latency Comparison</strong><br>
                <small>Response times</small>
            </a>

            <a href="memory.html" class="chart-link">
                <div class="icon">💾</div>
                <strong>Memory Usage</strong><br>
                <small>Resource consumption</small>
            </a>

            <a href="cpu.html" class="chart-link">
                <div class="icon">🔥</div>
                <strong>CPU Usage</strong><br>
                <small>Processing efficiency</small>
            </a>

            <a href="scalability.html" class="chart-link">
                <div class="icon">📈</div>
                <strong>Scalability Analysis</strong><br>
                <small>Performance vs size</small>
            </a>
        </div>

        <div class="footer">
            <p>Generated from benchmark results • Dataset sizes: 10K, 100K, 1M records</p>
            <p>Systems tested: Spatio, SpatiaLite, SurrealDB</p>
        </div>
    </div>
</body>
</html>"#,
        winner = find_overall_winner(results),
        fastest_ingestion = find_fastest_ingestion(results),
        ingestion_rate = format!("{:.2}", find_ingestion_rate(results)),
        best_query = find_best_query_system(results),
        query_rate = format!("{:.2}", find_query_rate(results)),
        lowest_memory = find_lowest_memory_system(results),
        memory_avg = format!("{:.1}", find_memory_avg(results)),
    );

    fs::write(output_dir.join("dashboard.html"), html)?;

    Ok(())
}

fn find_overall_winner(results: &[BenchmarkResult]) -> String {
    let mut system_scores: HashMap<String, f64> = HashMap::new();

    for result in results {
        *system_scores.entry(result.system.clone()).or_insert(0.0) += result.throughput;
    }

    system_scores
        .iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .map(|(system, _)| system.clone())
        .unwrap_or_else(|| "N/A".to_string())
}

fn find_fastest_ingestion(results: &[BenchmarkResult]) -> String {
    results
        .iter()
        .filter(|r| r.operation == "Data Ingestion" && r.dataset_size == 10000)
        .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
        .map(|r| r.system.clone())
        .unwrap_or_else(|| "N/A".to_string())
}

fn find_ingestion_rate(results: &[BenchmarkResult]) -> f64 {
    results
        .iter()
        .filter(|r| r.operation == "Data Ingestion" && r.dataset_size == 10000)
        .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
        .map(|r| r.throughput)
        .unwrap_or(0.0)
}

fn find_best_query_system(results: &[BenchmarkResult]) -> String {
    let query_ops = vec![
        "Point-in-Polygon",
        "Nearest Neighbor",
        "Distance Calculation",
    ];
    let mut system_avg: HashMap<String, Vec<f64>> = HashMap::new();

    for result in results {
        if query_ops.contains(&result.operation.as_str()) && result.dataset_size == 10000 {
            system_avg
                .entry(result.system.clone())
                .or_insert_with(Vec::new)
                .push(result.throughput);
        }
    }

    let mut averages: Vec<(String, f64)> = system_avg
        .iter()
        .map(|(system, throughputs)| {
            let avg = throughputs.iter().sum::<f64>() / throughputs.len() as f64;
            (system.clone(), avg)
        })
        .collect();

    averages.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    averages
        .first()
        .map(|(s, _)| s.clone())
        .unwrap_or_else(|| "N/A".to_string())
}

fn find_query_rate(results: &[BenchmarkResult]) -> f64 {
    let query_ops = vec![
        "Point-in-Polygon",
        "Nearest Neighbor",
        "Distance Calculation",
    ];
    let mut system_avg: HashMap<String, Vec<f64>> = HashMap::new();

    for result in results {
        if query_ops.contains(&result.operation.as_str()) && result.dataset_size == 10000 {
            system_avg
                .entry(result.system.clone())
                .or_insert_with(Vec::new)
                .push(result.throughput);
        }
    }

    let mut averages: Vec<f64> = system_avg
        .values()
        .map(|throughputs| throughputs.iter().sum::<f64>() / throughputs.len() as f64)
        .collect();

    averages.sort_by(|a, b| b.partial_cmp(a).unwrap());
    averages.first().copied().unwrap_or(0.0)
}

fn find_lowest_memory_system(results: &[BenchmarkResult]) -> String {
    let mut system_avg: HashMap<String, Vec<f64>> = HashMap::new();

    for result in results {
        system_avg
            .entry(result.system.clone())
            .or_insert_with(Vec::new)
            .push(result.memory_avg);
    }

    let mut averages: Vec<(String, f64)> = system_avg
        .iter()
        .map(|(system, memories)| {
            let avg = memories.iter().sum::<f64>() / memories.len() as f64;
            (system.clone(), avg)
        })
        .collect();

    averages.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    averages
        .first()
        .map(|(s, _)| s.clone())
        .unwrap_or_else(|| "N/A".to_string())
}

fn find_memory_avg(results: &[BenchmarkResult]) -> f64 {
    let mut system_avg: HashMap<String, Vec<f64>> = HashMap::new();

    for result in results {
        system_avg
            .entry(result.system.clone())
            .or_insert_with(Vec::new)
            .push(result.memory_avg);
    }

    let mut averages: Vec<f64> = system_avg
        .values()
        .map(|memories| memories.iter().sum::<f64>() / memories.len() as f64)
        .collect();

    averages.sort_by(|a, b| a.partial_cmp(b).unwrap());
    averages.first().copied().unwrap_or(0.0)
}
