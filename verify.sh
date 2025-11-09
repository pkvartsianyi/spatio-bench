#!/bin/bash
set -e

echo "════════════════════════════════════════════════════════════════════════════════"
echo "  SPATIO-BENCH VERIFICATION SCRIPT"
echo "════════════════════════════════════════════════════════════════════════════════"
echo ""

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Build the project
echo -e "${BLUE}[1/6]${NC} Building project in release mode..."
cargo build --release --quiet
echo -e "${GREEN}✓${NC} Build successful"
echo ""

# Test 1: Quick smoke test with all systems
echo -e "${BLUE}[2/6]${NC} Running quick smoke test (100 points, 1 run)..."
./target/release/spatio-bench --sizes 100 --runs 1 --warmup 0 --output results/smoke > /dev/null 2>&1
if [ $? -eq 0 ]; then
    echo -e "${GREEN}✓${NC} All 3 systems executed successfully"
else
    echo -e "${RED}✗${NC} Smoke test failed"
    exit 1
fi
echo ""

# Test 2: Test each system individually
echo -e "${BLUE}[3/6]${NC} Testing individual systems..."
for system in spatio spatialite surrealdb; do
    echo -n "  Testing $system... "
    ./target/release/spatio-bench --sizes 200 --runs 1 --warmup 0 --systems $system --output results/test_$system > /dev/null 2>&1
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓${NC}"
    else
        echo -e "${RED}✗${NC}"
        exit 1
    fi
done
echo ""

# Test 3: Test each operation individually
echo -e "${BLUE}[4/6]${NC} Testing individual operations..."
for op in ingestion indexing pip knn distance; do
    echo -n "  Testing $op... "
    ./target/release/spatio-bench --sizes 150 --runs 1 --warmup 0 --operations $op --output results/test_$op > /dev/null 2>&1
    if [ $? -eq 0 ]; then
        echo -e "${GREEN}✓${NC}"
    else
        echo -e "${RED}✗${NC}"
        exit 1
    fi
done
echo ""

# Test 4: Test multiple dataset sizes
echo -e "${BLUE}[5/6]${NC} Testing multiple dataset sizes..."
./target/release/spatio-bench --sizes 100,500,1000 --runs 2 --warmup 1 --output results/multi_size > /dev/null 2>&1
if [ $? -eq 0 ]; then
    echo -e "${GREEN}✓${NC} Multiple dataset sizes work correctly"
else
    echo -e "${RED}✗${NC} Multi-size test failed"
    exit 1
fi
echo ""

# Test 5: Comprehensive benchmark
echo -e "${BLUE}[6/6]${NC} Running comprehensive benchmark (this may take a minute)..."
./target/release/spatio-bench --sizes 5000 --runs 3 --warmup 1 --output results/comprehensive
if [ $? -eq 0 ]; then
    echo -e "${GREEN}✓${NC} Comprehensive benchmark completed"
else
    echo -e "${RED}✗${NC} Comprehensive benchmark failed"
    exit 1
fi
echo ""

# Verify report files were generated
echo -e "${YELLOW}Checking generated reports:${NC}"
for format in md json csv html; do
    if [ "$format" = "md" ]; then
        file="results/comprehensive/benchmark_report.md"
    elif [ "$format" = "html" ]; then
        file="results/comprehensive/benchmark_report.html"
    elif [ "$format" = "json" ]; then
        file="results/comprehensive/benchmark_report.json"
    else
        file="results/comprehensive/benchmark_results.csv"
    fi

    if [ -f "$file" ]; then
        size=$(du -h "$file" | cut -f1)
        echo -e "  ${GREEN}✓${NC} $format report generated ($size)"
    else
        echo -e "  ${RED}✗${NC} $format report missing"
        exit 1
    fi
done
echo ""

# Show sample results
echo "════════════════════════════════════════════════════════════════════════════════"
echo -e "${GREEN}  ALL TESTS PASSED!${NC}"
echo "════════════════════════════════════════════════════════════════════════════════"
echo ""
echo -e "${YELLOW}Sample Results (5000 points, 3 runs):${NC}"
echo ""
cat results/comprehensive/benchmark_report.md | grep -A 20 "## Detailed Results" | head -25
echo ""
echo "════════════════════════════════════════════════════════════════════════════════"
echo "Full results available in: results/comprehensive/"
echo "  • Markdown: benchmark_report.md"
echo "  • JSON:     benchmark_report.json"
echo "  • CSV:      benchmark_results.csv"
echo "  • HTML:     benchmark_report.html"
echo "════════════════════════════════════════════════════════════════════════════════"
