#!/bin/bash
# Direct test of RRD export function

cd /home/daniah/ESP32-Rust

echo "Testing RRD database export..."
echo ""

# Run the example that tests exports
cargo run --release --features streaming --example test_exports 2>&1 | grep -A 30 "RRD Export"

echo ""
echo "========================================="
echo "Checking for .rrd files..."
echo "========================================="
ls -lh csi_exports/*.rrd 2>/dev/null || echo "No .rrd files created by example"
echo ""
