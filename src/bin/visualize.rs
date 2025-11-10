//! Visualization tool for generating interactive charts and dashboards from benchmark results

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use tera::{Context as TeraContext, Tera};

#[derive(Debug, Deserialize, Serialize)]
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
    latency_std_dev: f64,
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
    #[serde(rename = "Energy (J)")]
    energy: f64,
    #[serde(rename = "Avg Power (W)")]
    avg_power: f64,
}

#[derive(Debug, Serialize)]
struct DatasetAnalysis {
    dataset_size: usize,
    dataset_size_formatted: String,
    fastest_ingestion: String,
    ingestion_throughput: f64,
    best_pip: String,
    pip_throughput: f64,
    best_distance: String,
    distance_throughput: f64,
    lowest_memory: String,
    memory_avg: f64,
    lowest_energy: String,
    energy_joules: f64,
    operation_results: Vec<OperationResult>,
}

#[derive(Debug, Serialize)]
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
    energy_joules: f64,
    avg_power_watts: f64,
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 && args[1] == "serve" {
        serve()?;
    } else {
        generate()?;
    }

    Ok(())
}

fn generate() -> Result<()> {
    println!("Generating visualization files...");

    // Read benchmark results
    let csv_path = "results/benchmark_results.csv";
    let results = read_csv(csv_path)?;

    // Create output directory
    let output_dir = "results/charts";
    fs::create_dir_all(output_dir)?;

    // Initialize Tera template engine
    let mut tera = Tera::new("templates/**/*.tera")?;
    tera.autoescape_on(vec![]);

    // Generate data.json
    println!("Creating data.json");
    generate_data_json(&results, output_dir)?;

    // Analyze results per dataset
    let datasets = analyze_per_dataset(&results);

    // Get unique systems and dataset sizes
    let systems: Vec<String> = get_unique_systems(&results);
    let dataset_sizes: Vec<usize> = get_unique_sizes(&results);

    // Generate per-operation charts
    println!("Generating per-operation charts");
    generate_operation_pages(&tera, &results, &systems, &dataset_sizes, output_dir)?;

    // Generate main dashboard
    println!("Generating dashboard");
    generate_dashboard(&tera, &datasets, &systems, &dataset_sizes, output_dir)?;

    // Generate energy dashboard
    println!("Generating energy dashboard");
    generate_energy_dashboard(&tera, &datasets, &results, output_dir)?;

    println!("\nCharts generated successfully");
    println!("Output directory: {}", output_dir);
    println!("\nTo view charts, run:");
    println!("   just serve");
    println!("   or");
    println!("   ./target/release/visualize serve");
    println!("\nThen open: http://localhost:8000/");

    Ok(())
}

fn serve() -> Result<()> {
    use tiny_http::{Response, Server};

    let server = Server::http("0.0.0.0:8000").unwrap();
    println!("Starting web server at http://localhost:8000/");
    println!("Press Ctrl+C to stop");

    for request in server.incoming_requests() {
        let url = request.url().to_string();
        let path = if url == "/" || url == "" {
            "results/charts/dashboard.html"
        } else {
            &format!("results/charts{}", url)
        };

        let response = if let Ok(content) = fs::read(path) {
            let content_type = if path.ends_with(".html") {
                "text/html"
            } else if path.ends_with(".json") {
                "application/json"
            } else if path.ends_with(".css") {
                "text/css"
            } else if path.ends_with(".js") {
                "application/javascript"
            } else {
                "application/octet-stream"
            };

            Response::from_data(content).with_header(
                tiny_http::Header::from_bytes(&b"Content-Type"[..], content_type.as_bytes())
                    .unwrap(),
            )
        } else {
            Response::from_string("404 Not Found").with_status_code(404)
        };

        let _ = request.respond(response);
    }

    Ok(())
}

fn read_csv(path: &str) -> Result<Vec<BenchmarkResult>> {
    let mut reader = csv::Reader::from_path(path)?;
    let mut results = Vec::new();

    for record in reader.deserialize() {
        let result: BenchmarkResult = record?;
        results.push(result);
    }

    Ok(results)
}

fn generate_data_json(results: &[BenchmarkResult], output_dir: &str) -> Result<()> {
    let json = serde_json::to_string_pretty(results)?;
    fs::write(format!("{}/data.json", output_dir), json)?;
    Ok(())
}

fn analyze_per_dataset(results: &[BenchmarkResult]) -> Vec<DatasetAnalysis> {
    let sizes: Vec<usize> = get_unique_sizes(results);
    let mut analyses = Vec::new();

    for &size in &sizes {
        let size_results: Vec<&BenchmarkResult> =
            results.iter().filter(|r| r.dataset_size == size).collect();

        // Find best performers
        let ingestion_results: Vec<&BenchmarkResult> = size_results
            .iter()
            .filter(|r| r.operation == "Data Ingestion")
            .copied()
            .collect();

        let pip_results: Vec<&BenchmarkResult> = size_results
            .iter()
            .filter(|r| r.operation == "Point-in-Polygon")
            .copied()
            .collect();

        let distance_results: Vec<&BenchmarkResult> = size_results
            .iter()
            .filter(|r| r.operation == "Distance Calculation")
            .copied()
            .collect();

        let fastest_ingestion = ingestion_results
            .iter()
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|r| (r.system.clone(), r.throughput))
            .unwrap_or(("N/A".to_string(), 0.0));

        let best_pip = pip_results
            .iter()
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|r| (r.system.clone(), r.throughput))
            .unwrap_or(("N/A".to_string(), 0.0));

        let best_distance = distance_results
            .iter()
            .max_by(|a, b| a.throughput.partial_cmp(&b.throughput).unwrap())
            .map(|r| (r.system.clone(), r.throughput))
            .unwrap_or(("N/A".to_string(), 0.0));

        let lowest_memory = size_results
            .iter()
            .min_by(|a, b| a.memory_avg.partial_cmp(&b.memory_avg).unwrap())
            .map(|r| (r.system.clone(), r.memory_avg))
            .unwrap_or(("N/A".to_string(), 0.0));

        let lowest_energy = size_results
            .iter()
            .min_by(|a, b| a.energy.partial_cmp(&b.energy).unwrap())
            .map(|r| (r.system.clone(), r.energy))
            .unwrap_or(("N/A".to_string(), 0.0));

        let operation_results: Vec<OperationResult> = size_results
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
                energy_joules: r.energy,
                avg_power_watts: r.avg_power,
            })
            .collect();

        analyses.push(DatasetAnalysis {
            dataset_size: size,
            dataset_size_formatted: format_number(size),
            fastest_ingestion: fastest_ingestion.0,
            ingestion_throughput: fastest_ingestion.1,
            best_pip: best_pip.0,
            pip_throughput: best_pip.1,
            best_distance: best_distance.0,
            distance_throughput: best_distance.1,
            lowest_memory: lowest_memory.0,
            memory_avg: lowest_memory.1,
            lowest_energy: lowest_energy.0,
            energy_joules: lowest_energy.1,
            operation_results,
        });
    }

    analyses
}

fn generate_operation_pages(
    tera: &Tera,
    _results: &[BenchmarkResult],
    systems: &[String],
    dataset_sizes: &[usize],
    output_dir: &str,
) -> Result<()> {
    let operations = vec!["Data Ingestion", "Point-in-Polygon", "Distance Calculation"];

    for operation in operations {
        let mut context = TeraContext::new();
        context.insert("operation_name", operation);
        context.insert("systems_js", &format!("{:?}", systems));
        context.insert("dataset_sizes_js", &format!("{:?}", dataset_sizes));

        let x_labels: Vec<String> = dataset_sizes.iter().map(|s| format_number(*s)).collect();
        context.insert("x_axis_labels_js", &format!("{:?}", x_labels));

        let formatted_sizes: Vec<String> =
            dataset_sizes.iter().map(|s| format_number(*s)).collect();
        context.insert("dataset_sizes_formatted", &formatted_sizes.join(", "));

        let html = tera.render("operation.html.tera", &context)?;

        let filename = operation.to_lowercase().replace(" ", "_").replace("-", "_");
        fs::write(format!("{}/operation_{}.html", output_dir, filename), html)?;
    }

    Ok(())
}

fn generate_dashboard(
    tera: &Tera,
    datasets: &[DatasetAnalysis],
    systems: &[String],
    dataset_sizes: &[usize],
    output_dir: &str,
) -> Result<()> {
    let mut context = TeraContext::new();
    context.insert("per_dataset_analyses", datasets);
    context.insert("systems_formatted", &systems.join(", "));

    let formatted_sizes: Vec<String> = dataset_sizes.iter().map(|s| format_number(*s)).collect();
    context.insert("dataset_sizes_formatted", &formatted_sizes.join(", "));
    context.insert("dataset_sizes_arrow", &formatted_sizes.join(" → "));

    let html = tera.render("dashboard.html.tera", &context)?;
    fs::write(format!("{}/dashboard.html", output_dir), html)?;

    Ok(())
}

fn generate_energy_dashboard(
    tera: &Tera,
    datasets: &[DatasetAnalysis],
    results: &[BenchmarkResult],
    output_dir: &str,
) -> Result<()> {
    let mut context = TeraContext::new();
    context.insert("datasets", datasets);
    context.insert("per_dataset_analyses", datasets);

    // Calculate total energy per system
    let systems = get_unique_systems(results);
    let mut system_totals: HashMap<String, f64> = HashMap::new();

    for system in &systems {
        let total: f64 = results
            .iter()
            .filter(|r| &r.system == system)
            .map(|r| r.energy)
            .sum();
        system_totals.insert(system.clone(), total);
    }

    context.insert("systems", &systems);
    context.insert("system_totals", &system_totals);

    let html = tera.render("energy.html.tera", &context)?;
    fs::write(format!("{}/energy.html", output_dir), html)?;

    Ok(())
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

fn get_unique_sizes(results: &[BenchmarkResult]) -> Vec<usize> {
    let mut sizes: Vec<usize> = results
        .iter()
        .map(|r| r.dataset_size)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    sizes.sort();
    sizes
}

fn format_number(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{}M", n / 1_000_000)
    } else if n >= 1_000 {
        format!("{}K", n / 1_000)
    } else {
        n.to_string()
    }
}
