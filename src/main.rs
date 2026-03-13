use anyhow::Result;
use clap::Parser;
use colored::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// The pattern to search for
    pattern: String,

    /// The path to the file or directory to search in
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Case-insensitive search
    #[arg(short, long)]
    ignore_case: bool,

    /// Show line numbers
    #[arg(short, long)]
    line_number: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    run_grep(&cli)
}

fn run_grep(cli: &Cli) -> Result<()> {
    let pattern = if cli.ignore_case {
        cli.pattern.to_lowercase()
    } else {
        cli.pattern.clone()
    };

    for entry in WalkDir::new(&cli.path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let _ = process_file(entry.path(), cli, &pattern);
        }
    }

    Ok(())
}

fn process_file(path: &Path, cli: &Cli, pattern: &str) -> Result<()> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return Ok(()), // Skip files that can't be opened
    };
    let mut reader = BufReader::new(file);

    let mut line = String::new();
    let mut line_num = 0;
    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        line_num += 1;
        // Remove newline characters for searching and printing
        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }

        let found = if cli.ignore_case {
            line.to_lowercase().contains(pattern)
        } else {
            line.contains(pattern)
        };

        if found {
            let display_path = path.display().to_string().bright_blue();
            let line_num_str = if cli.line_number {
                format!("{}:", line_num).yellow()
            } else {
                "".clear()
            };

            // Highlight the pattern in the line
            let highlighted_line = highlight_pattern(&line, &cli.pattern, cli.ignore_case);
            println!("{} {}{}", display_path, line_num_str, highlighted_line);
        }
        line.clear();
    }
    Ok(())
}

fn highlight_pattern(line: &str, pattern: &str, ignore_case: bool) -> String {
    let mut result = String::new();
    let mut last_end = 0;
    let search_line = if ignore_case {
        line.to_lowercase()
    } else {
        line.to_string()
    };
    let search_pattern = if ignore_case {
        pattern.to_lowercase()
    } else {
        pattern.to_string()
    };

    for (start, _) in search_line.match_indices(&search_pattern) {
        result.push_str(&line[last_end..start]);
        result.push_str(&line[start..start + pattern.len()].red().bold().to_string());
        last_end = start + pattern.len();
    }
    result.push_str(&line[last_end..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::env;

    #[test]
    fn test_process_file_unreadable() {
        let test_dir = env::temp_dir().join("unreadable_file_test_proc");
        let _ = fs::remove_dir_all(&test_dir);
        fs::create_dir_all(&test_dir).unwrap();

        let file_path = test_dir.join("unreadable.txt");
        let mut file = File::create(&file_path).unwrap();
        writeln!(file, "secret").unwrap();

        #[cfg(unix)]
        {
            let mut perms = fs::metadata(&file_path).unwrap().permissions();
            perms.set_mode(0o000); // Remove all permissions
            fs::set_permissions(&file_path, perms).unwrap();
        }

        let cli = Cli {
            pattern: "secret".to_string(),
            path: test_dir.clone(),
            ignore_case: false,
            line_number: false,
        };

        // Test that process_file handles the unreadable file gracefully
        let result = process_file(&file_path, &cli, "secret");
        assert!(result.is_ok()); // The function should return Ok(()) and not panic

        // Cleanup
        #[cfg(unix)]
        {
            let mut perms = fs::metadata(&file_path).unwrap().permissions();
            perms.set_mode(0o644); // Restore permissions so it can be deleted
            fs::set_permissions(&file_path, perms).unwrap();
        }
        let _ = fs::remove_dir_all(&test_dir);
    }
}
