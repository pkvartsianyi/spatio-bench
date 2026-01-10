# Spatio-Bench Justfile
# Run `just --list` to see all available commands

# Variables
bench_bin := "./target/release/spatio-bench"
viz_bin := "./target/release/visualize"
default_sizes := "10000,100000"
default_runs := "1"

# Default recipe - show help
default:
    @just --list

# Build the project in release mode
build:
    cargo build --release

# Build both benchmark and visualization tools
build-all:
    cargo build --release --bin spatio-bench
    cargo build --release --bin visualize

# Run quick benchmark (small dataset for testing)
bench-quick:
    just bench-custom "1000,5000" "2"

# Run standard benchmark (10K, 100K with 1 run)
bench:
    {{bench_bin}} -s {{default_sizes}} -r {{default_runs}}

# Run comprehensive benchmark (with warmup)
bench-full:
    {{bench_bin}} -s {{default_sizes}},1000000 -r 5 -w 2

# Run all benchmarks (standard)
bench-all: build-all bench

# Run benchmark with custom sizes
bench-custom sizes runs=default_runs:
    {{bench_bin}} -s {{sizes}} -r {{runs}}

# Generate visualizations from benchmark results
visualize:
    {{viz_bin}}

# Start web server to view charts
serve:
    cargo build --release --bin visualize
    {{viz_bin}} serve

# Run benchmark, generate visualizations, and serve
bench-serve: bench serve

# Run benchmark and generate visualizations (no server)
bench-viz: bench visualize
    @echo "Benchmark complete!"
    @echo "Run 'just serve' to view the dashboard"

# Run quick benchmark and visualize
quick: bench-quick visualize
    @echo "Quick benchmark complete!"
    @echo "Run 'just serve' to view the dashboard"

# Clean benchmark results
clean-results:
    rm -rf results/

# Clean build artifacts
clean-build:
    cargo clean

# Clean everything (build artifacts and results)
clean-all: clean-build clean-results

# View benchmark results in terminal
results:
    @echo "=== Latest Benchmark Results ==="
    @cat results/benchmark_report.md 2>/dev/null || echo "No results found. Run 'just bench' first."

# View CSV results
results-csv:
    @echo "=== CSV Results ==="
    @column -t -s',' results/benchmark_results.csv 2>/dev/null || echo "No CSV results found."

# Open dashboard in browser (requires web server)
dashboard:
    @echo "Opening dashboard..."
    @echo "Make sure to run 'just serve' in another terminal first"
    open http://localhost:8000/dashboard.html

# Run specific operation benchmark
bench-operation op:
    {{bench_bin}} --operations {{op}} -s {{default_sizes}}

# Run benchmark for specific system
bench-system sys:
    {{bench_bin}} --systems {{sys}} -s {{default_sizes}}

# Run tests
test:
    cargo test

# Run tests with output
test-verbose:
    cargo test -- --nocapture

# Format code
fmt:
    cargo fmt

# Check code formatting
fmt-check:
    cargo fmt --check

# Run clippy linter
lint:
    cargo clippy -- -D warnings

# Run all checks (format, lint, test)
check: fmt-check lint test

# Show benchmark help
help:
    {{bench_bin}} --help

# Install dependencies
install-deps:
    @echo "Checking Rust installation..."
    @rustc --version || (echo "Please install Rust: https://rustup.rs" && exit 1)
    @echo "All dependencies satisfied"

# Verify installation
verify: install-deps build-all
    @echo "Spatio-bench is ready to use!"
    @echo ""
    @echo "Quick start:"
    @echo "  just quick          - Run quick benchmark and visualize"
    @echo "  just bench-viz      - Run full benchmark and visualize"
    @echo "  just bench          - Run benchmark only"
    @echo "  just visualize      - Generate charts from existing results"

# Clean data volume and containers
clean-data:
    docker-compose down -v
    rm -rf ./data

# Start Docker containers for external databases (with cleanup)
docker-up: clean-data
    docker-compose up -d
    @echo "Waiting for containers to be healthy..."
    sleep 5
    docker-compose ps

# Stop Docker containers
docker-down:
    docker-compose down

# Benchmark external databases (PostGIS, Redis, Tile38)
bench-external: docker-up
    {{bench_bin}} --systems postgis,redis,tile38 -s 1000,10000 -r 3

# Benchmark all systems (requires Docker)
all: docker-up bench-serve docker-down
