use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tiny_http::{Response, Server};

#[derive(Debug, Deserialize, Serialize, Clone)]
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
    let args: Vec<String> = std::env::args().collect();

    // Check if user wants to start server
    if args.len() > 1 && args[1] == "serve" {
        return serve_charts();
    }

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

    println!("🎨 Generating visualization files...");

    // 1. Generate data.json (source for all charts)
    println!("  → Creating data.json");
    let data_json = serde_json::to_string_pretty(&results)?;
    fs::write(output_dir.join("data.json"), data_json)?;

    // 2. Generate HTML files (no embedded data, loads from data.json)
    println!("  → Generating per-operation charts");
    generate_per_operation_charts(&output_dir)?;

    println!("  → Generating dashboard");
    generate_dashboard(&results, &output_dir)?;

    println!("\n✅ All charts generated successfully!");
    println!("📂 Output directory: {}", output_dir.display());
    println!("\n⚠️  IMPORTANT: Charts require a web server to load data dynamically.");
    println!("\n🌐 To view charts, run:");
    println!("   just serve");
    println!("   # or");
    println!("   ./target/release/visualize serve");
    println!("\n   Then open: http://localhost:8000/dashboard.html");

    Ok(())
}

fn serve_charts() -> Result<(), Box<dyn std::error::Error>> {
    let server = Server::http("127.0.0.1:8000").map_err(|e| {
        format!(
            "Failed to start server on port 8000: {}. Is another server running?",
            e
        )
    })?;

    println!("🌐 Starting Rust HTTP server...");
    println!("📂 Serving from: results/charts/");
    println!("\n✅ Server running at: http://localhost:8000");
    println!("   Open: http://localhost:8000/dashboard.html");
    println!("\n   Press Ctrl+C to stop\n");

    let base_path = PathBuf::from("results/charts");

    for request in server.incoming_requests() {
        let url_path = request.url();

        // Default to dashboard.html
        let file_path = if url_path == "/" || url_path.is_empty() {
            base_path.join("dashboard.html")
        } else {
            base_path.join(url_path.trim_start_matches('/'))
        };

        // Security: prevent directory traversal
        if !file_path.starts_with(&base_path) {
            let response = Response::from_string("403 Forbidden").with_status_code(403);
            let _ = request.respond(response);
            continue;
        }

        if file_path.exists() && file_path.is_file() {
            match fs::read(&file_path) {
                Ok(contents) => {
                    let content_type = get_content_type(&file_path);
                    let response = Response::from_data(contents).with_header(
                        tiny_http::Header::from_bytes(
                            &b"Content-Type"[..],
                            content_type.as_bytes(),
                        )
                        .unwrap(),
                    );
                    let _ = request.respond(response);
                }
                Err(_) => {
                    let response =
                        Response::from_string("500 Internal Server Error").with_status_code(500);
                    let _ = request.respond(response);
                }
            }
        } else {
            let response = Response::from_string("404 Not Found").with_status_code(404);
            let _ = request.respond(response);
        }
    }

    Ok(())
}

fn get_content_type(path: &Path) -> String {
    match path.extension().and_then(|s| s.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("json") => "application/json",
        Some("js") => "application/javascript",
        Some("css") => "text/css",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
    .to_string()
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

fn generate_per_operation_charts(output_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let operations = vec![
        ("Data Ingestion", "data_ingestion"),
        ("Spatial Indexing", "spatial_indexing"),
        ("Point-in-Polygon", "point_in_polygon"),
        ("Nearest Neighbor", "nearest_neighbor"),
        ("Distance Calculation", "distance_calculation"),
    ];

    for (operation_name, operation_id) in &operations {
        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>{} - Spatio-Bench</title>
    <script src="https://cdn.jsdelivr.net/npm/echarts@5.4.2/dist/echarts.min.js"></script>
    <style>
        body {{
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            margin: 0;
            padding: 20px;
            background: #f5f5f5;
        }}
        .container {{
            max-width: 1400px;
            margin: 0 auto;
            background: white;
            border-radius: 10px;
            padding: 30px;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
        }}
        h1 {{
            text-align: center;
            color: #667eea;
            margin-bottom: 10px;
        }}
        .subtitle {{
            text-align: center;
            color: #666;
            margin-bottom: 30px;
        }}
        #chart {{
            width: 100%;
            height: 600px;
        }}
        .back-link {{
            display: inline-block;
            margin-bottom: 20px;
            color: #667eea;
            text-decoration: none;
        }}
        .back-link:hover {{
            text-decoration: underline;
        }}
        .loading {{
            text-align: center;
            padding: 100px;
            color: #666;
        }}
        .error {{
            text-align: center;
            padding: 100px;
            color: #d32f2f;
        }}
    </style>
</head>
<body>
    <div class="container">
        <a href="dashboard.html" class="back-link">← Back to Dashboard</a>
        <h1>{}</h1>
        <p class="subtitle">Performance scalability across 10K, 100K, and 1M dataset sizes</p>
        <div id="chart">
            <div class="loading">Loading chart data...</div>
        </div>
    </div>

    <script>
        // Load data dynamically from data.json
        fetch('data.json')
            .then(response => {{
                if (!response.ok) {{
                    throw new Error('Failed to load data.json');
                }}
                return response.json();
            }})
            .then(data => {{
                // Filter data for this operation
                const operationData = data.filter(r => r.Operation === '{}');

                // Group by system
                const systems = ['Spatio', 'SpatiaLite', 'SurrealDB'];
                const colors = {{'Spatio': '#00D7FF', 'SpatiaLite': '#00FF87', 'SurrealDB': '#FFAF00'}};
                const sizes = [10000, 100000, 1000000];

                const series = systems.map(system => {{
                    const systemData = sizes.map(size => {{
                        const record = operationData.find(r =>
                            r.System === system && r['Dataset Size'] === size
                        );
                        return record ? record['Throughput (ops/s)'] : 0;
                    }});

                    return {{
                        name: system,
                        type: 'line',
                        smooth: true,
                        data: systemData,
                        lineStyle: {{ width: 3 }},
                        itemStyle: {{ color: colors[system] }}
                    }};
                }});

                // Create chart
                const chartDom = document.getElementById('chart');
                chartDom.innerHTML = '';
                const chart = echarts.init(chartDom);

                const option = {{
                    tooltip: {{
                        trigger: 'axis',
                        formatter: function(params) {{
                            let result = params[0].axisValue + '<br/>';
                            params.forEach(param => {{
                                result += param.marker + ' ' + param.seriesName + ': ' +
                                         param.value.toFixed(2) + ' ops/s<br/>';
                            }});
                            return result;
                        }}
                    }},
                    legend: {{
                        data: systems,
                        bottom: 20
                    }},
                    grid: {{
                        left: '3%',
                        right: '4%',
                        bottom: '15%',
                        containLabel: true
                    }},
                    xAxis: {{
                        type: 'category',
                        data: ['10K', '100K', '1M'],
                        name: 'Dataset Size'
                    }},
                    yAxis: {{
                        type: 'value',
                        name: 'Throughput (ops/s)'
                    }},
                    series: series,
                    toolbox: {{
                        feature: {{
                            saveAsImage: {{ title: 'Download' }},
                            dataZoom: {{ title: {{ zoom: 'Zoom', back: 'Reset' }} }}
                        }}
                    }}
                }};

                chart.setOption(option);
                window.addEventListener('resize', () => chart.resize());
            }})
            .catch(error => {{
                console.error('Error loading data:', error);
                document.getElementById('chart').innerHTML =
                    '<div class="error">⚠️  Error loading chart data.<br><br>' +
                    'Make sure you\'re viewing this page through a web server.<br>' +
                    'Run: <code>just serve</code> or <code>cd results/charts && python3 -m http.server 8000</code></div>';
            }});
    </script>
</body>
</html>"#,
            operation_name, operation_name, operation_name
        );

        let filename = format!("operation_{}.html", operation_id);
        fs::write(output_dir.join(&filename), html)?;
    }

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
        .refresh-note {{
            background: #fff3cd;
            border: 1px solid #ffc107;
            border-radius: 4px;
            padding: 15px;
            margin-bottom: 20px;
            text-align: center;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>🗺️ Spatio-Bench Performance Dashboard</h1>
        <p class="subtitle">Comprehensive Geospatial Database Benchmarking Results</p>

        <div class="refresh-note">
            ℹ️ This dashboard loads data dynamically from <code>data.json</code><br>
            After running new benchmarks, run <code>just visualize</code> to update data.json
        </div>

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

        <h2 style="text-align: center; color: #667eea; margin-top: 40px;">📊 Performance by Operation</h2>
        <p style="text-align: center; color: #666; margin-bottom: 30px;">
            Click any operation to see how all three systems scale across 10K, 100K, and 1M datasets
        </p>

        <div class="chart-links">
            <a href="operation_data_ingestion.html" class="chart-link">
                <div class="icon">📥</div>
                <strong>Data Ingestion</strong><br>
                <small>10K → 100K → 1M</small>
            </a>
            <a href="operation_spatial_indexing.html" class="chart-link">
                <div class="icon">🗂️</div>
                <strong>Spatial Indexing</strong><br>
                <small>10K → 100K → 1M</small>
            </a>
            <a href="operation_point_in_polygon.html" class="chart-link">
                <div class="icon">📍</div>
                <strong>Point-in-Polygon</strong><br>
                <small>10K → 100K → 1M</small>
            </a>
            <a href="operation_nearest_neighbor.html" class="chart-link">
                <div class="icon">🎯</div>
                <strong>Nearest Neighbor</strong><br>
                <small>10K → 100K → 1M</small>
            </a>
            <a href="operation_distance_calculation.html" class="chart-link">
                <div class="icon">📏</div>
                <strong>Distance Calculation</strong><br>
                <small>10K → 100K → 1M</small>
            </a>
        </div>

        <div class="footer">
            <p>Generated from benchmark results • Dataset sizes: 10K, 100K, 1M records</p>
            <p>Systems tested: Spatio, SpatiaLite, SurrealDB</p>
            <p style="margin-top: 20px; font-size: 12px;">
                Data loaded from: <code>data.json</code> | Last updated: <span id="lastUpdated">Loading...</span>
            </p>
        </div>
    </div>

    <script>
        // Load timestamp from data.json
        fetch('data.json')
            .then(response => response.json())
            .then(data => {{
                const now = new Date().toLocaleString();
                document.getElementById('lastUpdated').textContent = now;
            }})
            .catch(error => {{
                document.getElementById('lastUpdated').textContent = 'Error loading data';
            }});
    </script>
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
