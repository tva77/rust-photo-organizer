use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

/// OPTIMIZATION #12: Implement comprehensive throughput benchmark
/// Generates synthetic JPEG files with valid EXIF and measures pipeline performance

/// Create a minimal valid JPEG with EXIF data
fn create_test_jpeg(path: &PathBuf, index: usize, timestamp: &str) -> std::io::Result<()> {
    // Minimal JPEG structure with APP1 (EXIF) marker
    // This is a simplified JPEG that includes basic markers for EXIF extraction
    let mut data = Vec::new();
    
    // SOI marker
    data.extend_from_slice(&[0xFF, 0xD8]);
    
    // APP1 marker for EXIF
    data.extend_from_slice(&[0xFF, 0xE1]);
    
    // Create minimal EXIF segment
    let exif_header = b"Exif\x00\x00";
    let tiff_header = b"II*\x00";  // Little-endian TIFF
    let ifd_offset: u32 = 8;
    
    // Build minimal IFD with DateTimeOriginal
    let mut exif_data = Vec::new();
    exif_data.extend_from_slice(exif_header);
    exif_data.extend_from_slice(tiff_header);
    exif_data.extend_from_slice(&ifd_offset.to_le_bytes());
    
    // Number of directory entries (1)
    exif_data.extend_from_slice(&1u16.to_le_bytes());
    
    // DateTimeOriginal tag (0x9003)
    exif_data.extend_from_slice(&0x9003u16.to_le_bytes());  // Tag
    exif_data.extend_from_slice(&2u16.to_le_bytes());      // Type: ASCII
    exif_data.extend_from_slice(&20u32.to_le_bytes());     // Count
    exif_data.extend_from_slice(&26u32.to_le_bytes());     // Value offset
    
    // Next IFD offset (0 = no more IFDs)
    exif_data.extend_from_slice(&0u32.to_le_bytes());
    
    // DateTime string at offset 26
    let datetime = format!("{}\x00", timestamp);
    exif_data.extend_from_slice(datetime.as_bytes());
    exif_data.extend_from_slice(&vec![0u8; 20 - datetime.len()]);  // Pad to 20 bytes
    
    // Write APP1 length (includes length bytes)
    let app1_length = (exif_data.len() + 2) as u16;
    data.extend_from_slice(&app1_length.to_be_bytes());
    data.extend_from_slice(&exif_data);
    
    // SOF0 marker (Start of Frame - Baseline DCT)
    data.extend_from_slice(&[0xFF, 0xC0]);
    data.extend_from_slice(&[0x00, 0x0B]);  // Length
    data.extend_from_slice(&[0x08, 0x00, 0x01]);  // 8-bit, 1 pixel high
    data.extend_from_slice(&[0x00, 0x01]);  // 1 pixel wide
    data.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);  // 1 component
    
    // DHT marker (Define Huffman Table) - minimal
    data.extend_from_slice(&[0xFF, 0xC4]);
    data.extend_from_slice(&[0x00, 0x1F]);  // Length
    data.extend_from_slice(&[0x00]);  // DC table
    data.extend_from_slice(&[0x00; 16]);  // Number of codes for each length
    data.extend_from_slice(&[0x00]);  // Symbol
    
    // SOS marker (Start of Scan)
    data.extend_from_slice(&[0xFF, 0xDA]);
    data.extend_from_slice(&[0x00, 0x08]);  // Length
    data.extend_from_slice(&[0x01, 0x01, 0x00, 0x00, 0x3F, 0x00]);  // 1 component
    
    // Minimal scan data
    data.extend_from_slice(&[0x00]);
    
    // EOI marker
    data.extend_from_slice(&[0xFF, 0xD9]);
    
    fs::write(path, data)
}

/// Setup: Create test directory with N JPEG files
fn setup_test_files(count: usize) -> (TempDir, PathBuf) {
    let temp_dir = TempDir::new().unwrap();
    let source_dir = temp_dir.path().join("source");
    fs::create_dir_all(&source_dir).unwrap();
    
    for i in 0..count {
        let timestamp = format!("2024:01:{:02} 12:00:00", (i % 30) + 1);
        let path = source_dir.join(format!("IMG_{:04}.jpg", i));
        create_test_jpeg(&path, i, &timestamp).unwrap();
    }
    
    (temp_dir, source_dir)
}

fn bench_throughput(c: &mut Criterion) {
    let file_counts = vec![50, 100, 250, 500];
    
    let mut group = c.benchmark_group("throughput");
    group.measurement_time(std::time::Duration::from_secs(30));
    group.sample_size(10);
    
    // OPTIMIZATION #12: Create runtime once outside the benchmark loop
    let rt = tokio::runtime::Runtime::new().unwrap();
    
    for count in file_counts {
        group.throughput(Throughput::Elements(count as u64));
        
        group.bench_with_input(
            BenchmarkId::new("files_per_minute", count),
            &count,
            |b, &n| {
                // Use iter_batched to separate setup from timed code
                b.iter_batched(
                    || setup_test_files(n),
                    |(_temp_dir, source_dir)| {
                        rt.block_on(async {
                            let dest_dir = _temp_dir.path().join("dest");
                            fs::create_dir_all(&dest_dir).unwrap();
                            
                            // Run the pipeline (this is the timed part)
                            let start = std::time::Instant::now();
                            
                            // Use the pipeline directly
                            use forg::pipeline::{discover, executor, plan};
                            use forg::pattern::Pattern;
                            use forg::progress::ProgressTracker;
                            use forg::config::ConflictMode;
                            use std::sync::Arc;
                            
                            let progress = Arc::new(ProgressTracker::new(false));
                            let files = discover::discover(&source_dir, true, &progress).unwrap();
                            
                            let filename_pattern = Pattern::parse("{date}_{seq:04d}.{ext}").unwrap();
                            let folder_pattern = Pattern::parse("YYYY-MM").unwrap();
                            
                            let chunk_size = 100usize;
                            let io_limit = 4usize;
                            let io_semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(io_limit));
                            
                            for chunk in files.chunks(chunk_size) {
                                let chunk: Vec<_> = chunk.iter().cloned().collect();
                                let mut records = Vec::with_capacity(chunk.len());
                                
                                // Extract metadata
                                for path in chunk {
                                    use forg::metadata::exif;
                                    let mut record = forg::pipeline::FileRecord::new(path.clone());
                                    match exif::extract_exif(&path) {
                                        Ok(metadata) => record.metadata = Some(metadata),
                                        Err(e) => {
                                            record.status = forg::pipeline::FileStatus::Error;
                                            record.error = Some(e.to_string());
                                        }
                                    }
                                    records.push(record);
                                }
                                
                                // Build plan
                                plan::build_plan(&mut records, &filename_pattern, &folder_pattern, &dest_dir, ConflictMode::Rename).unwrap();
                                
                                // Execute
                                executor::execute(&mut records, false, false, &progress, std::sync::Arc::clone(&io_semaphore)).await.unwrap();
                            }
                            
                            let elapsed = start.elapsed();
                            let files_per_min = (n as f64 / elapsed.as_secs_f64()) * 60.0;
                            
                            files_per_min
                        })
                    },
                    criterion::BatchSize::PerIteration,
                );
            },
        );
    }
    
    group.finish();
}

criterion_group!(benches, bench_throughput);
criterion_main!(benches);
