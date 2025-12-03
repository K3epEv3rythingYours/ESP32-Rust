// Test script to verify CSV and RRD export functionality
use esp_csi_tui_rs::types::{CSIFrame, Bandwidth, SubcarrierData};
use esp_csi_tui_rs::export;
use chrono::Utc;
use num_complex::Complex32;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing CSV and RRD export functionality...\n");

    // Create test data
    let mut frames = Vec::new();
    
    for i in 0..10 {
        let mut subcarriers = Vec::new();
        for j in 0..64 {
            let amplitude = 50.0 + (j as f32) * 0.5 + (i as f32) * 2.0;
            let phase = (j as f32) * 0.1 + (i as f32) * 0.05;
            
            subcarriers.push(SubcarrierData {
                index: j as u16,
                amplitude,
                phase,
                complex: Complex32::from_polar(amplitude, phase),
            });
        }
        
        frames.push(CSIFrame {
            timestamp: Utc::now(),
            mac_address: [0x48, 0xf6, 0xee, 0x99, 0xc9, 0x38],
            rssi: -50 - (i as i8),
            channel: 6,
            bandwidth: Bandwidth::BW20MHz,
            subcarriers,
        });
        
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    println!("Generated {} test frames", frames.len());

    // Create exports directory
    std::fs::create_dir_all("./csi_exports")?;

    // Test CSV export
    println!("\n1. Testing CSV export...");
    let csv_path = "./csi_exports/test_export.csv";
    match export::export_frames(&frames, csv_path, export::ExportFormat::CSV) {
        Ok(_) => {
            println!("   ✓ CSV export successful: {}", csv_path);
            let metadata = std::fs::metadata(csv_path)?;
            println!("   File size: {} bytes", metadata.len());
            
            // Show first few lines
            let content = std::fs::read_to_string(csv_path)?;
            let lines: Vec<&str> = content.lines().take(5).collect();
            println!("   Preview:");
            for line in lines {
                println!("   {}", line);
            }
        }
        Err(e) => println!("   ✗ CSV export failed: {}", e),
    }

    // Test RRD export
    #[cfg(feature = "streaming")]
    {
        println!("\n2. Testing RRD database export...");
        let rrd_path = "./csi_exports/test_export.rrd";
        match export::rrd::export_database(&frames, rrd_path) {
            Ok(_) => {
                println!("   ✓ RRD database export successful: {}", rrd_path);
                let metadata = std::fs::metadata(rrd_path)?;
                println!("   File size: {} bytes", metadata.len());
                
                // Test that we can query the database
                println!("   Testing database integrity...");
                let output = std::process::Command::new("rrdtool")
                    .args(&["info", rrd_path])
                    .output();
                
                match output {
                    Ok(result) if result.status.success() => {
                        let info = String::from_utf8_lossy(&result.stdout);
                        let lines: Vec<&str> = info.lines().take(10).collect();
                        println!("   Database info (first 10 lines):");
                        for line in lines {
                            println!("     {}", line);
                        }
                    }
                    _ => println!("   Could not query database info"),
                }
            }
            Err(e) => println!("   ✗ RRD database export failed: {}", e),
        }
    }

    #[cfg(not(feature = "streaming"))]
    {
        println!("\n2. RRD export skipped (streaming feature not enabled)");
    }

    println!("\n✓ Export functionality test complete!");
    println!("\nExported files are in: ./csi_exports/");
    
    Ok(())
}
