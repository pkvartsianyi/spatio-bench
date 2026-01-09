# Spatio-Bench Justfile
# Run `just --list` to see all available commands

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
    ./target/release/spatio-bench -s 1000,5000 -r 2

# Run standard benchmark (10K, 100K, 1M with 5 runs)
bench:
    ./target/release/spatio-bench -s 10000,100000,1000000 -r 5

# Run comprehensive benchmark (with warmup)
bench-full:
    ./target/release/spatio-bench -s 10000,100000,1000000 -r 5 -w 2

# Run all benchmarks (standard)
bench-all:
    cargo build --release --bin spatio-bench
    ./target/release/spatio-bench -s 10000,100000 -r 5

# Run benchmark with custom sizes
bench-custom sizes runs="5":
    ./target/release/spatio-bench -s {{sizes}} -r {{runs}}

# Generate visualizations from benchmark results
visualize:
    ./target/release/visualize

# Start web server to view charts
serve:
    cargo build --release --bin visualize
    ./target/release/visualize serve

# Run benchmark, generate visualizations, and serve
bench-serve:
    cargo build --release --bin spatio-bench
    ./target/release/spatio-bench -s 10000,100000 -r 5
    cargo build --release --bin visualize
    ./target/release/visualize
    @echo "Benchmark complete! Starting server..."
    ./target/release/visualize serve

# Run benchmark and generate visualizations (no server)
bench-viz:
    cargo build --release --bin spatio-bench
    ./target/release/spatio-bench -s 10000,100000,1000000 -r 5
    cargo build --release --bin visualize
    ./target/release/visualize
    @echo "Benchmark complete!"
    @echo "Run 'just serve' to view the dashboard"

# Run quick benchmark and visualize
quick:
    cargo build --release --bin spatio-bench
    ./target/release/spatio-bench -s 1000,5000 -r 2
    cargo build --release --bin visualize
    ./target/release/visualize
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
    ./target/release/spatio-bench --operations {{op}} -s 10000,100000

# Run benchmark for specific system
bench-system sys:
    ./target/release/spatio-bench --systems {{sys}} -s 10000,100000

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
    ./target/release/spatio-bench --help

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

# Start Docker containers for external databases
docker-up:
    docker-compose up -d
    @echo "Waiting for containers to be healthy..."
    sleep 5
    docker-compose ps

# Stop Docker containers
docker-down:
    docker-compose down

# Benchmark external databases (PostGIS, Redis, Tile38)
bench-external: docker-up
    ./target/release/spatio-bench --systems postgis,redis,tile38 -s 1000,10000 -r 3

# Benchmark all systems (requires Docker)
all: docker-up bench-serve
