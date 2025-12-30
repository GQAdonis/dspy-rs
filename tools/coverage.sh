#!/bin/bash
set -e

# Define colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo "🔍 Checking for cargo-tarpaulin..."
if ! cargo tarpaulin --version &> /dev/null; then
    echo -e "${RED}Error: cargo-tarpaulin is not installed.${NC}"
    echo "Please install it using: cargo install cargo-tarpaulin"
    exit 1
fi

echo -e "${YELLOW}🚀 Running tests and generating coverage report...${NC}"
echo "This may take a few minutes..."

# Create coverage directory if it doesn't exist
mkdir -p coverage_report

# Enable pipefail to capture tarpaulin failure
set -o pipefail

# Run tarpaulin
# --workspace: cover all crates
# --out Html --out Xml: generate reports
# --output-dir: save to coverage_report/
# --ignore-tests: exclude test files from coverage stats
# We explicitly set feature flags if needed, but for now we rely on defaults or workspace config.
# Note: If tests require 'local' features (like rust-bert), they might be skipped or fail if not enabled.
# For coverage of everything, we might want --all-features, but 'local' is heavy.
# Let's stick to default features for the general suite, or respect what's in Cargo.toml.
if cargo tarpaulin --workspace --out Html --out Xml --output-dir coverage_report --ignore-tests 2>&1 | tee coverage_output.log; then
    echo -e "${GREEN}✅ Tests completed successfully.${NC}"
else
    echo -e "${RED}❌ Some tests failed.${NC}"
    exit 1
fi

# Extract coverage percentage
# Look for line 'Coverage Results: X.XX%' or 'X.XX% coverage'
set +e
COVERAGE_LINE=$(grep "Coverage Results:" coverage_output.log | tail -n 1)
if [ -z "$COVERAGE_LINE" ]; then
    COVERAGE_LINE=$(grep "% coverage" coverage_output.log | tail -n 1)
fi
set -e

PERCENTAGE=$(echo "$COVERAGE_LINE" | grep -o "[0-9]*\.[0-9]*%")

echo "----------------------------------------------------------------"
if [ -n "$PERCENTAGE" ]; then
    echo -e "📊 Total Code Coverage: ${GREEN}${PERCENTAGE}${NC}"
else
    echo -e "${YELLOW}⚠️  Could not parse coverage percentage.${NC}"
fi
echo -e "📄 HTML Report: ${GREEN}coverage_report/tarpaulin-report.html${NC}"
echo "----------------------------------------------------------------"
