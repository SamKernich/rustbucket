/* 
This file implements the basic Unix ls command, including the following flags 

    -l : long format
    -a : lists all files and directories including hidden ones
    -h : outputs in human readable format
    -R : list subdirectories recursively
    -d : list directories themselves and not their contents.
    -S : sorts by size, largest file first. 
    -t : sort by modification time. 
    -X : sort alphabetically by entry extension.
*/

use crate::colours::{RED, RESET, BOLD, YELLOW, BLUE};
use tabled::{Table, Tabled};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Tabled)]
struct FileInfo {
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Size")]
    size: String,
    #[tabled(rename = "Modified")]
    modified: String,
    #[tabled(rename = "Type")]
    kind: String,
}

/// Matches the incoming arguments passed from the builtins.rs file to which flags (if any) are set.
/// 
/// # Arguments
/// * args: the incoming arguments passed with ls. 
/// 
/// # Returns
/// A tabled output that displays the current directory
/// 
pub fn builtin_ls(args: &[&str]) -> String {
    
    let path = match env::current_dir() {
        Ok(p)  => p,
        Err(e) => return format!("{}Exception: cannot find current path: {}{}\n", RED, e, RESET),
    };

    if args.is_empty() {
        return default_display(&path);
    }

    let mut flags = std::collections::HashSet::new();
    let target: Option<&str> = None;

    for arg in args {
        if arg.starts_with("--") {
            flags.insert(arg.to_string());
        } else if arg.starts_with('-') {
            for ch in arg.chars().skip(1) {
                flags.insert(ch.to_string());
            }
        } else {
            return format!("{}Error: Incorrect flag argument. Check valid flags using --help{}\n", RED, RESET);
        }
    }

    let display_path = match target {
        Some(t) => PathBuf::from(t),
        None    => path,
    };

    if flags.contains("--help") {
        return format!(
            "{}{}Welcome to rustbucket implementation of ls.{}\nUsage: ls [Options].\n    -l : long format\n    -a : lists all files and directories including hidden ones\n    -h : outputs in human readable format\n    -R : list subdirectories recursively\n    -d : list directories themselves and not their contents\n    -S : sorts by size, largest file first\n    -t : sort by modification time\n    -X : sort alphabetically by entry extension\n",
            BOLD, YELLOW, RESET
        );
    }

    let show_hidden    = flags.contains("a");
    let human_readable = flags.contains("h");
    let recursive      = flags.contains("R");
    let dirs_only      = flags.contains("d");
    let sort_size      = flags.contains("S");
    let sort_time      = flags.contains("t");
    let sort_ext       = flags.contains("X");

    if recursive {
        return recurse(&display_path, show_hidden, human_readable);
    }

    let mut entries = collect_entries(&display_path, show_hidden, human_readable);

    if dirs_only {
        entries.retain(|e| e.kind == "Dir");
    }

    if sort_size {
        entries.sort_by(|a, b| parse_size_bytes(&b.size).cmp(&parse_size_bytes(&a.size)));
    } else if sort_time {
        entries.sort_by(|a, b| b.modified.cmp(&a.modified));
    } else if sort_ext {
        entries.sort_by(|a, b| {
            let ext_a = std::path::Path::new(&a.name)
                .extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            let ext_b = std::path::Path::new(&b.name)
                .extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            ext_a.cmp(&ext_b)
        });
    } else {
        entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }

    render_table(entries)
}

/// Collects directory entries from the given path into a Vec of [`FileInfo`].
///
/// # Arguments
/// * `path` - The directory to read
/// * `show_hidden` - If `true`, includes hidden files (starting with `.`)
/// * `human_readable` - If `true`, formats file sizes as KB/MB/GB
///
/// # Returns
/// A `Vec<FileInfo>` sorted by name, or empty if the directory cannot be read.
///
/// # Example
/// ```
/// let entries = collect_entries(&path, false, true);
/// ```
fn collect_entries(path: &PathBuf, show_hidden: bool, human_readable: bool) -> Vec<FileInfo> {
    
    // Creates an entry list matching the struct to format the display
    let mut entries = Vec::new();

    // Compares validity of current path
    let read_dir = match fs::read_dir(path) {
        Ok(rd) => rd,
        Err(e) => {
            eprintln!("{}ls: cannot read directory: {}{}", RED, e, RESET);
            return entries;
        }
    };

    // For every file/dir in the path, go through and extract information to be displayed in the table output
    for entry in read_dir {
        let entry = match entry {
            Ok(e)  => e,
            Err(e) => { eprintln!("{}ls: error reading entry: {}{}", RED, e, RESET); continue; }
        };

        let name = entry.file_name().into_string().unwrap_or_default();

        if !show_hidden && name.starts_with('.') {
            continue;
        }

        let entry_path = entry.path();
        let is_dir = entry_path.is_dir();

        let metadata = match fs::metadata(&entry_path) {
            Ok(m)  => m,
            Err(e) => { eprintln!("{}ls: cannot stat '{}': {}{}", RED, name, e, RESET); continue; }
        };

        let size = if is_dir {
            "-".to_string()
        } else if human_readable {
            format_size(metadata.len())
        } else {
            format!("{} B", metadata.len())
        };

        let kind     = if is_dir { "Dir".to_string() } else { "File".to_string() };
        let modified = metadata.modified().map(format_modified).unwrap_or_else(|_| "Unknown".to_string());

        entries.push(FileInfo { name, size, modified, kind });
    }

    entries
}

// Renders the table with directory names coloured blue
fn render_table(entries: Vec<FileInfo>) -> String {
    if entries.is_empty() {
        return "(empty)\n".to_string();
    }

    let dir_names: Vec<String> = entries
        .iter()
        .filter(|e| e.kind == "Dir")
        .map(|e| e.name.clone())
        .collect();

    let mut table = Table::new(entries).to_string();

    for name in &dir_names {
        table = table.replace(name.as_str(), &format!("{}{}{}", BLUE, name, RESET));
    }

    format!("{}\n", table)
}
// -R: recursively lists subdirectories
fn recurse(path: &PathBuf, show_hidden: bool, human_readable: bool) -> String {
    let mut output = format!("{}:\n", path.display());

    let entries = collect_entries(path, show_hidden, human_readable);
    let subdirs: Vec<String> = entries
        .iter()
        .filter(|e| e.kind == "Dir")
        .map(|e| e.name.clone())
        .collect();

    output.push_str(&render_table(entries));

    for subdir in subdirs {
        let sub_path = path.join(&subdir);
        output.push('\n');
        output.push_str(&recurse(&sub_path, show_hidden, human_readable));
    }

    output
}

fn default_display(path: &PathBuf) -> String {
    let mut entries = collect_entries(path, false, true);
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    render_table(entries)
}

// Parses size string back to bytes for size sorting
fn parse_size_bytes(size: &str) -> u64 {
    if size == "-" { return 0; }
    let parts: Vec<&str> = size.splitn(2, ' ').collect();
    if parts.len() < 2 { return 0; }
    let val: f64 = parts[0].parse().unwrap_or(0.0);
    match parts[1] {
        "GB" => (val * 1_073_741_824.0) as u64,
        "MB" => (val * 1_048_576.0) as u64,
        "KB" => (val * 1_024.0) as u64,
        _    => val as u64,
    }
}

fn format_size(bytes: u64) -> String {
    if bytes >= 1_073_741_824 {
        format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
    } else if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1_024 {
        format!("{:.1} KB", bytes as f64 / 1_024.0)
    } else {
        format!("{} B", bytes)
    }
}


fn format_modified(modified: std::time::SystemTime) -> String {
    let secs = modified
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let mins  = (secs / 60) % 60;
    let hours = (secs / 3600) % 24;
    let days  = secs / 86400;

    let mut year = 1970u32;
    let mut remaining = days;
    loop {
        let days_in_year = if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) { 366 } else { 365 };
        if remaining < days_in_year { break; }
        remaining -= days_in_year;
        year += 1;
    }

    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut month = 1u32;
    for &md in &month_days {
        if remaining < md { break; }
        remaining -= md;
        month += 1;
    }
    let day = remaining + 1;

    format!("{:04}-{:02}-{:02} {:02}:{:02}", year, month, day, hours, mins)
}