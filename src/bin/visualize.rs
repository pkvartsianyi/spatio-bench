use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tera::{Context, Tera};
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

#[derive(Debug, Serialize, Clone)]
struct DatasetAnalysis {
    dataset_size: usize,
    dataset_size_formatted: String,
    fastest_ingestion: String,
    ingestion_throughput: f64,
    best_indexing: String,
    indexing_throughput: f64,
    best_pip: String,
    pip_throughput: f64,
    best_distance: String,
    distance_throughput: f64,
    lowest_memory: String,
    memory_avg: f64,
    operation_results: Vec<OperationResult>,
}

#[derive(Debug, Serialize, Clone)]
struct OperationResult {
    operation: String,
    system: String,
    throughput: f64,
    latency: f64,
    latency_p95: f64,
    latency_p99: f64,
    memory_avg: f64,
    memory_peak: f64,
    cpu_avg: f64,
    cpu_peak: f64,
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

    // 2. Generate HTML files using Tera templates
    println!("  → Generating per-operation charts");
    generate_per_operation_charts(&results, &output_dir)?;

    println!("  → Generating dashboard");
    generate_dashboard(&results, &output_dir)?;

    println!("\n✅ All charts generated successfully!");
    println!("📂 Output directory: {}", output_dir.display());
    println!("\n⚠️  IMPORTANT: Charts require a web server to load data dynamically.");
    println!("\n🌐 To view charts, run:");
    println!("   just serve");
    println!("   # or");
    println!("   ./target/release/visualize serve");
    println!("\n   Then open: http://localhost:8000/");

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
    println!("   Dashboard: http://localhost:8000/");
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

fn generate_per_operation_charts(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    // Initialize Tera with templates directory
    let tera = match Tera::new("templates/**/*.tera") {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Template parsing error: {}", e);
            return Err(Box::new(e));
        }
    };

    // Extract metadata from benchmark results
    let dataset_sizes = get_unique_dataset_sizes(results);
    let systems = get_unique_systems(results);
    let dataset_sizes_formatted = format_dataset_sizes(&dataset_sizes);

    // Convert dataset sizes to JSON array for JavaScript
    let dataset_sizes_json: Vec<String> = dataset_sizes.iter().map(|s| s.to_string()).collect();
    let dataset_sizes_js = format!("[{}]", dataset_sizes_json.join(", "));

    // Convert systems to JSON array for JavaScript
    let systems_json: Vec<String> = systems.iter().map(|s| format!("'{}'", s)).collect();
    let systems_js = format!("[{}]", systems_json.join(", "));

    // Create x-axis labels
    let x_axis_labels: Vec<String> = dataset_sizes
        .iter()
        .map(|s| {
            if *s >= 1_000_000 {
                format!("'{}M'", s / 1_000_000)
            } else if *s >= 1_000 {
                format!("'{}K'", s / 1_000)
            } else {
                format!("'{}'", s)
            }
        })
        .collect();
    let x_axis_labels_js = format!("[{}]", x_axis_labels.join(", "));

    let operations = vec![
        ("Data Ingestion", "data_ingestion"),
        ("Spatial Indexing", "spatial_indexing"),
        ("Point-in-Polygon", "point_in_polygon"),
        ("Distance Calculation", "distance_calculation"),
    ];

    for (operation_name, operation_id) in &operations {
        let mut context = Context::new();
        context.insert("operation_name", operation_name);
        context.insert("dataset_sizes_formatted", &dataset_sizes_formatted);
        context.insert("systems_js", &systems_js);
        context.insert("dataset_sizes_js", &dataset_sizes_js);
        context.insert("x_axis_labels_js", &x_axis_labels_js);

        let html = tera.render("operation.html.tera", &context)?;
        let filename = format!("operation_{}.html", operation_id);
        fs::write(output_dir.join(&filename), html)?;
    }

    Ok(())
}

fn generate_dashboard(
    results: &[BenchmarkResult],
    output_dir: &PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    // Initialize Tera with templates directory
    let tera = match Tera::new("templates/**/*.tera") {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Template parsing error: {}", e);
            return Err(Box::new(e));
        }
    };

    // Extract metadata from benchmark results
    let dataset_sizes = get_unique_dataset_sizes(results);
    let systems = get_unique_systems(results);
    let dataset_sizes_formatted = format_dataset_sizes(&dataset_sizes);
    let dataset_sizes_arrow = format_dataset_sizes_arrow(&dataset_sizes);
    let systems_formatted = systems.join(", ");

    // Analyze results per dataset
    let per_dataset_analyses = analyze_per_dataset(results);

    // Create template context
    let mut context = Context::new();
    context.insert("winner", &find_overall_winner(results));
    context.insert("fastest_ingestion", &find_fastest_ingestion(results));
    context.insert(
        "ingestion_rate",
        &format!("{:.2}", find_ingestion_rate(results)),
    );
    context.insert("best_query", &find_best_query_system(results));
    context.insert("query_rate", &format!("{:.2}", find_query_rate(results)));
    context.insert("lowest_memory", &find_lowest_memory_system(results));
    context.insert("memory_avg", &format!("{:.1}", find_memory_avg(results)));
    context.insert("dataset_sizes_formatted", &dataset_sizes_formatted);
    context.insert("dataset_sizes_arrow", &dataset_sizes_arrow);
    context.insert("systems_formatted", &systems_formatted);
    context.insert("per_dataset_analyses", &per_dataset_analyses);
    context.insert("systems", &systems);

    // Render template
    let html = tera.render("dashboard.html.tera", &context)?;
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
    let query_ops = vec!["Point-in-Polygon", "Distance Calculation"];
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
    let query_ops = vec!["Point-in-Polygon", "Distance Calculation"];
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

fn get_unique_dataset_sizes(results: &[BenchmarkResult]) -> Vec<usize> {
    let mut sizes: Vec<usize> = results
        .iter()
        .map(|r| r.dataset_size)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    sizes.sort();
    sizes
}

fn get_unique_systems(results: &[BenchmarkResult]) -> Vec<String> {
    let mut systems: Vec<String> = results
        .iter()
        .map(|r| r.system.clone())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    systems.sort();
    systems
}

fn format_dataset_sizes(sizes: &[usize]) -> String {
    sizes
        .iter()
        .map(|s| {
            if *s >= 1_000_000 {
                format!("{}M", s / 1_000_000)
            } else if *s >= 1_000 {
                format!("{}K", s / 1_000)
            } else {
                s.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_dataset_sizes_arrow(sizes: &[usize]) -> String {
    sizes
        .iter()
        .map(|s| {
            if *s >= 1_000_000 {
                format!("{}M", s / 1_000_000)
            } else if *s >= 1_000 {
                format!("{}K", s / 1_000)
            } else {
                s.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" → ")
}

fn analyze_per_dataset(results: &[BenchmarkResult]) -> Vec<DatasetAnalysis> {
    let dataset_sizes = get_unique_dataset_sizes(results);
    let mut analyses = Vec::new();

    for &size in &dataset_sizes {
        let size_results: Vec<&BenchmarkResult> =
            results.iter().filter(|r| r.dataset_size == size).collect();

        // Find best performers for each operation
        let fastest_ingestion = size_results
            .iter()
            .filter(|r| r.operation == "Data Ingestion")
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|r| (r.system.clone(), r.throughput))
            .unwrap_or_else(|| ("N/A".to_string(), 0.0));

        let best_indexing = size_results
            .iter()
            .filter(|r| r.operation == "Spatial Indexing")
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|r| (r.system.clone(), r.throughput))
            .unwrap_or_else(|| ("N/A".to_string(), 0.0));

        let best_pip = size_results
            .iter()
            .filter(|r| r.operation == "Point-in-Polygon")
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|r| (r.system.clone(), r.throughput))
            .unwrap_or_else(|| ("N/A".to_string(), 0.0));

        let best_distance = size_results
            .iter()
            .filter(|r| r.operation == "Distance Calculation")
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|r| (r.system.clone(), r.throughput))
            .unwrap_or_else(|| ("N/A".to_string(), 0.0));

        // Find lowest memory usage
        let mut system_memory: HashMap<String, Vec<f64>> = HashMap::new();
        for result in &size_results {
            system_memory
                .entry(result.system.clone())
                .or_insert_with(Vec::new)
                .push(result.memory_avg);
        }

        let lowest_memory = system_memory
            .iter()
            .map(|(system, memories)| {
                let avg = memories.iter().sum::<f64>() / memories.len() as f64;
                (system.clone(), avg)
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .unwrap_or_else(|| ("N/A".to_string(), 0.0));

        // Collect all operation results for this dataset
        let mut operation_results: Vec<OperationResult> = size_results
            .iter()
            .map(|r| OperationResult {
                operation: r.operation.clone(),
                system: r.system.clone(),
                throughput: r.throughput,
                latency: r.latency,
                latency_p95: r.latency_p95,
                latency_p99: r.latency_p99,
                memory_avg: r.memory_avg,
                memory_peak: r.memory_peak,
                cpu_avg: r.cpu_avg,
                cpu_peak: r.cpu_peak,
            })
            .collect();

        // Sort by operation then system for consistent display
        operation_results.sort_by(|a, b| {
            a.operation
                .cmp(&b.operation)
                .then_with(|| a.system.cmp(&b.system))
        });

        let dataset_size_formatted = if size >= 1_000_000 {
            format!("{}M", size / 1_000_000)
        } else if size >= 1_000 {
            format!("{}K", size / 1_000)
        } else {
            size.to_string()
        };

        analyses.push(DatasetAnalysis {
            dataset_size: size,
            dataset_size_formatted,
            fastest_ingestion: fastest_ingestion.0,
            ingestion_throughput: fastest_ingestion.1,
            best_indexing: best_indexing.0,
            indexing_throughput: best_indexing.1,
            best_pip: best_pip.0,
            pip_throughput: best_pip.1,
            best_distance: best_distance.0,
            distance_throughput: best_distance.1,
            lowest_memory: lowest_memory.0,
            memory_avg: lowest_memory.1,
            operation_results,
        });
    }

    analyses
}
