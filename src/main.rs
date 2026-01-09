use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use spatio_bench::{BenchmarkConfig, BenchmarkRunner, SystemType};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "spatio-bench")]
#[command(about = "Benchmark geospatial database systems", long_about = None)]
struct Args {
    #[arg(
        short = 's',
        long,
        value_delimiter = ',',
        default_value = "10000,100000,1000000"
    )]
    sizes: Vec<usize>,

    #[arg(short = 'r', long, default_value = "5")]
    runs: usize,

    #[arg(short = 'w', long, default_value = "1")]
    warmup: usize,

    #[arg(short = 'o', long, default_value = "results")]
    output: PathBuf,

    #[arg(short = 'e', long)]
    energy: bool,

    #[arg(long, value_delimiter = ',')]
    systems: Option<Vec<String>>,

    #[arg(long, value_delimiter = ',')]
    operations: Option<Vec<String>>,

    #[arg(long)]
    dataset_path: Option<String>,

    #[arg(short = 'v', long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let args = Args::parse();

    print_banner();

    let systems = if let Some(sys_names) = args.systems {
        parse_systems(&sys_names)?
    } else {
        SystemType::all()
    };

    let config = BenchmarkConfig {
        dataset_sizes: args.sizes.clone(),
        num_runs: args.runs,
        warmup_runs: args.warmup,
        output_dir: args.output.to_string_lossy().to_string(),
        measure_energy: args.energy,
        systems,
        dataset_path: args.dataset_path,
    };

    print_config(&config);

    let runner = BenchmarkRunner::new(config);

    println!("\n{}", "Starting benchmark execution...".bold().green());
    println!("{}", "═".repeat(80).cyan());

    let results = match runner.run_all().await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("\n{}", "FATAL ERROR:".bold().red());
            eprintln!("Error: {}", e);
            for (i, cause) in e.chain().skip(1).enumerate() {
                eprintln!("  Caused by [{}]: {}", i, cause);
            }
            std::process::exit(1);
        }
    };

    println!("\n{}", "Benchmark execution completed!".bold().green());
    println!("{}", "═".repeat(80).cyan());

    println!("\n{}", "Generating reports...".bold().yellow());

    use spatio_bench::report::{BenchmarkReport, ReportConfig};

    let report_config = ReportConfig {
        dataset_sizes: runner.config().dataset_sizes.clone(),
        num_runs: runner.config().num_runs,
        warmup_runs: runner.config().warmup_runs,
        systems_tested: runner
            .config()
            .systems
            .iter()
            .map(|s| s.to_string())
            .collect(),
    };

    let report = BenchmarkReport::new(results, report_config);

    std::fs::create_dir_all(&args.output)?;
    report.save_all(&args.output)?;

    println!("\n{}", "Results saved successfully!".bold().green());
    print_summary(&report);

    Ok(())
}

fn print_banner() {
    println!("{}", "═".repeat(80).cyan());
    println!(
        "{}",
        "  SPATIO-BENCH: Geospatial Performance Benchmark Suite"
            .bold()
            .cyan()
    );
    println!("{}", "═".repeat(80).cyan());
    println!();
}

fn print_config(config: &BenchmarkConfig) {
    println!("{}", "Configuration:".bold().yellow());
    println!("  Dataset Sizes: {:?}", config.dataset_sizes);
    println!("  Runs per benchmark: {}", config.num_runs);
    println!("  Warmup runs: {}", config.warmup_runs);
    println!("  Output directory: {}", config.output_dir);
    println!(
        "  Energy measurement: {}",
        if config.measure_energy {
            "Enabled"
        } else {
            "Disabled"
        }
    );
    println!("  Systems: {:?}", config.systems);
    if let Some(path) = &config.dataset_path {
        println!("  Dataset path: {}", path);
    }
    println!();
}

fn print_summary(report: &spatio_bench::report::BenchmarkReport) {
    println!();
    println!("{}", "═".repeat(80).cyan());
    println!("{}", "  BENCHMARK SUMMARY".bold().cyan());
    println!("{}", "═".repeat(80).cyan());
    println!();

    println!("Total Benchmarks: {}", report.summary.total_benchmarks);
    println!("Total Duration: {:.2}s", report.summary.total_duration_secs);
    println!();

    println!("{}", "Overall Winner:".bold().green());
    println!("  {}", report.summary.overall_winner.bold().green());
    println!();

    println!("{}", "Winners by Operation:".bold().yellow());
    for (operation, winner) in &report.summary.winners_by_operation {
        println!(
            "  {}: {} ({:.2} {})",
            operation.bold(),
            winner.system.green(),
            winner.value,
            winner.metric
        );
    }
    println!();

    println!("{}", "Performance Ratios:".bold().yellow());
    for (comparison, ratio) in &report.comparison.performance_ratios {
        let color = if *ratio > 1.0 { "green" } else { "red" };
        println!(
            "  {}: {:.2}x",
            comparison,
            format!("{:.2}", ratio).color(color)
        );
    }
    println!();

    if !report.comparison.insights.is_empty() {
        println!("{}", "Key Insights:".bold().yellow());
        for insight in &report.comparison.insights {
            println!("  {}", insight);
        }
        println!();
    }

    println!("{}", "═".repeat(80).cyan());
}

fn parse_systems(names: &[String]) -> Result<Vec<SystemType>> {
    let mut systems = Vec::new();

    for name in names {
        match name.to_lowercase().as_str() {
            "spatio" => systems.push(SystemType::Spatio),
            "spatialite" => systems.push(SystemType::SpatiaLite),
            "surrealdb" => systems.push(SystemType::SurrealDB),
            "postgis" => systems.push(SystemType::PostGIS),
            "redis" => systems.push(SystemType::Redis),
            "spatio-server" | "spatioserver" => systems.push(SystemType::SpatioServer),
            _ => anyhow::bail!(
                "Unknown system: {}. Valid options: spatio, spatio-server, spatialite, surrealdb, postgis, redis",
                name
            ),
        }
    }

    Ok(systems)
}
