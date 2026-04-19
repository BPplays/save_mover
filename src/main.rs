use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, Duration};

#[derive(Parser, Debug)]
#[command(author, version, about = "Moves old save files keeping snapshots at intervals")]
struct Args {
	#[arg(short = 'd', default_value = ".")]
	directory: PathBuf,
	/// Interval to keep files (e.g., 1h, 10m, 30s)
	#[arg(short = 'i')]
	interval: String,

	/// Number of newest files to keep regardless of interval
	#[arg(short = 'k', default_value_t = 5)]
	keep: u64,
}

struct FileMeta {
	path: PathBuf,
	modified: SystemTime,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let args = Args::parse();
	let interval = humantime::parse_duration(&args.interval)?;

	let mut files = Vec::new();
	for entry in fs::read_dir(&args.directory)? {
		let entry = entry?;
		let path = entry.path();
		let modified = fs::metadata(&path)?.modified()?;
		files.push(FileMeta { path, modified });
	}

	// Sort files by modification time descending (newest first)
	files.sort_by(|a, b| b.modified.cmp(&a.modified));

	if files.is_empty() {
		println!("No files found.");
		return Ok(());
	}

	let moved_dir = &args.directory.join(PathBuf::from("_moved"));
	if !moved_dir.exists() {
		fs::create_dir(&moved_dir)?;
	}

	let mut base_time: Option<SystemTime> = None;
	let mut kept_count = 0;

	for file in files {
		// Skip files that are the _moved directory or the binary itself
		if file.path.file_name().map_or(false, |name| name == "_moved") {
			continue;
		}

		if kept_count < args.keep {
			// Keep the first k files
			if base_time.is_none() {
				base_time = Some(file.modified);
			}
			kept_count += 1;
			continue;
		}

		let base_t = base_time.expect("Base time should be set");

		// Check if the file is at least 'interval' older than base_time
		let diff = base_t.duration_since(file.modified).unwrap();

		if diff >= interval {
			// Keep this file as the new base
			base_time = Some(file.modified);
		} else {
			// Move to _moved
			let dest = moved_dir.join(file.path.file_name().unwrap());
			fs::rename(&file.path, dest)?;
		}
	}

	Ok(())
}
