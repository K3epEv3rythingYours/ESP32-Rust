#!/bin/bash
# Test script to run the app and quit after 5 seconds

echo "Starting ESP32 CSI TUI with mock data..."
echo "Will automatically quit and export after 5 seconds..."
echo ""

# Run the app in background and send 'q' after 5 seconds
(sleep 5 && echo "q") | timeout 10 ./target/release/esp-csi-tui

echo ""
echo "========================================================================"
echo "CHECKING EXPORTED FILES"
echo "========================================================================"

if [ -d "./csi_exports" ]; then
    echo ""
    echo "Files in csi_exports/:"
    ls -lh ./csi_exports/csi_*.{csv,sh} 2>/dev/null || echo "No auto-exported files found"
    
    # Find the most recent CSV file
    LATEST_CSV=$(ls -t ./csi_exports/csi_data_*.csv 2>/dev/null | head -1)
    LATEST_RRD=$(ls -t ./csi_exports/csi_commands_*.sh 2>/dev/null | head -1)
    
    if [ -f "$LATEST_CSV" ]; then
        echo ""
        echo "✓ CSV Export Found: $LATEST_CSV"
        echo "  Size: $(du -h "$LATEST_CSV" | cut -f1)"
        echo "  Lines: $(wc -l < "$LATEST_CSV")"
        echo "  First 3 lines:"
        head -3 "$LATEST_CSV" | sed 's/^/    /'
    else
        echo ""
        echo "✗ No CSV export found"
    fi
    
    if [ -f "$LATEST_RRD" ]; then
        echo ""
        echo "✓ RRD Export Found: $LATEST_RRD"
        echo "  Size: $(du -h "$LATEST_RRD" | cut -f1)"
        echo "  Lines: $(wc -l < "$LATEST_RRD")"
        echo "  Contains:"
        grep -c "^rrdtool create" "$LATEST_RRD" && echo "    - Database creation commands"
        grep -c "^rrdtool update" "$LATEST_RRD" && echo "    - $(grep -c '^rrdtool update' "$LATEST_RRD") update commands"
    else
        echo ""
        echo "✗ No RRD export found (requires --features streaming)"
    fi
else
    echo "✗ Export directory not found"
fi

echo ""
echo "========================================================================"
echo "✓ Test complete!"
echo "========================================================================"
