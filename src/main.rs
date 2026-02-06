use std::env;
use std::fs;
use std::path::Path;

const TEMP_PREFIX: &str = ".reff_";

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: reff <directory>");
        std::process::exit(1);
    }
    let dir = Path::new(&args[1]);
    if !dir.is_dir() {
        eprintln!("Error: '{}' is not a directory", dir.display());
        std::process::exit(1);
    }

    let rd = fs::read_dir(dir).map_err(|e| {
        eprintln!("Error reading directory: {}", e);
        std::process::exit(1);
    }).unwrap();
    let mut entries: Vec<fs::DirEntry> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .collect();

    entries.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    let count = entries.len();
    if count == 0 {
        eprintln!("No files in directory");
        std::process::exit(0);
    }

    let pad_width = count.to_string().len().max(1);
    let date = chrono::Local::now().format("%Y%m%d").to_string();

    let mut pairs: Vec<(std::path::PathBuf, String)> = Vec::with_capacity(count);
    for (i, entry) in entries.iter().enumerate() {
        let path = entry.path();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        let ext_dot = if ext.is_empty() { "" } else { "." };
        let new_name = format!(
            "{}{1:02$}{3}{4}",
            date,
            i + 1,
            pad_width,
            ext_dot,
            ext
        );
        pairs.push((path.clone(), new_name));
    }

    let temp_dir = dir.join(TEMP_PREFIX);
    if temp_dir.exists() {
        eprintln!("Error: temp path {} exists, abort", temp_dir.display());
        std::process::exit(1);
    }
    fs::create_dir_all(&temp_dir).map_err(|e| {
        eprintln!("Error creating temp dir: {}", e);
        std::process::exit(1);
    }).unwrap();

    for (i, (old_path, _)) in pairs.iter().enumerate() {
        let temp_path = temp_dir.join(i.to_string());
        fs::rename(old_path, &temp_path).map_err(|e| {
            eprintln!("Error renaming {} to temp: {}", old_path.display(), e);
            std::process::exit(1);
        }).unwrap();
    }

    for (i, (_, new_name)) in pairs.iter().enumerate() {
        let temp_path = temp_dir.join(i.to_string());
        let dest = dir.join(new_name);
        fs::rename(&temp_path, &dest).map_err(|e| {
            eprintln!("Error renaming temp to {}: {}", dest.display(), e);
            std::process::exit(1);
        }).unwrap();
    }

    fs::remove_dir(&temp_dir).map_err(|e| {
        eprintln!("Warning: could not remove temp dir: {}", e);
    }).unwrap_or(());

    println!("Renamed {} files.", count);
}
