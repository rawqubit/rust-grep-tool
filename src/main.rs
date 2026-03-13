use anyhow::Result;
use clap::Parser;
use colored::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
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
    let pattern = if cli.ignore_case {
        cli.pattern.to_lowercase()
    } else {
        cli.pattern.clone()
    };

    for entry in WalkDir::new(&cli.path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let path = entry.path();
            let file = match File::open(path) {
                Ok(f) => f,
                Err(_) => continue, // Skip files that can't be opened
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
                    line.to_lowercase().contains(&pattern)
                } else {
                    line.contains(&pattern)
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
        }
    }

    Ok(())
}

fn highlight_pattern(line: &str, pattern: &str, ignore_case: bool) -> String {
    if pattern.is_empty() {
        return line.to_string();
    }

    if !ignore_case {
        let mut result = String::new();
        let mut last_end = 0;
        for (start, part) in line.match_indices(pattern) {
            result.push_str(&line[last_end..start]);
            result.push_str(&part.red().bold().to_string());
            last_end = start + part.len();
        }
        result.push_str(&line[last_end..]);
        return result;
    }

    // Case-insensitive matching with Unicode support
    let mut result = String::new();
    let mut last_end = 0;
    let search_line = line.to_lowercase();
    let search_pattern = pattern.to_lowercase();

    // Map each byte in the lowercased string back to its corresponding original character's start and end byte indices.
    let mut map = Vec::with_capacity(search_line.len());
    for (orig_start, c) in line.char_indices() {
        let orig_end = orig_start + c.len_utf8();
        for _ in 0..c.to_lowercase().to_string().len() {
            map.push((orig_start, orig_end));
        }
    }

    for (start_lowered, _) in search_line.match_indices(&search_pattern) {
        let end_lowered = start_lowered + search_pattern.len();

        let original_start = map[start_lowered].0;
        let original_end = map[end_lowered - 1].1;

        if original_start >= last_end {
            result.push_str(&line[last_end..original_start]);
            result.push_str(&line[original_start..original_end].red().bold().to_string());
            last_end = original_end;
        }
    }

    result.push_str(&line[last_end..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use colored::*;

    #[test]
    fn test_highlight_pattern_case_sensitive() {
        let line = "Hello world";
        let pattern = "world";
        let result = highlight_pattern(line, pattern, false);
        assert!(result.contains("world"));
        assert!(result.contains("Hello "));
    }

    #[test]
    fn test_highlight_pattern_case_insensitive() {
        let line = "Hello World";
        let pattern = "world";
        let result = highlight_pattern(line, pattern, true);
        assert!(result.contains("World"));
        assert!(result.contains("Hello "));
    }

    #[test]
    fn test_highlight_pattern_multiple_matches() {
        let line = "banana";
        let pattern = "a";
        let result = highlight_pattern(line, pattern, false);
        let red_a = "a".red().bold().to_string();
        assert_eq!(result, format!("b{}n{}n{}", red_a, red_a, red_a));
    }

    #[test]
    fn test_highlight_pattern_no_match() {
        let line = "Hello world";
        let pattern = "rust";
        let result = highlight_pattern(line, pattern, false);
        assert_eq!(result, "Hello world");
    }

    #[test]
    fn test_highlight_pattern_unicode_correctness() {
        let line = "İ";
        let pattern = "i";
        // This used to panic but should now handle Unicode correctly
        let result = highlight_pattern(line, pattern, true);
        assert!(result.contains("İ"));
    }

    #[test]
    fn test_highlight_pattern_empty_pattern() {
        let line = "Hello";
        let pattern = "";
        let result = highlight_pattern(line, pattern, false);
        assert_eq!(result, "Hello");
    }
}
