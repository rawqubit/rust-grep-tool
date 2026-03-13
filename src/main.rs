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
    let mut result = String::new();
    let mut last_end = 0;

    if pattern.is_empty() {
        return line.to_string();
    }

    if !ignore_case {
        for (start, _) in line.match_indices(pattern) {
            result.push_str(&line[last_end..start]);
            result.push_str(&line[start..start + pattern.len()].red().bold().to_string());
            last_end = start + pattern.len();
        }
        result.push_str(&line[last_end..]);
        return result;
    }

    if pattern.is_ascii() {
        let pat_bytes = pattern.as_bytes();
        let pat_len = pat_bytes.len();
        let line_bytes = line.as_bytes();
        let mut i = 0;

        let p0_lower = pat_bytes[0].to_ascii_lowercase();
        let p0_upper = pat_bytes[0].to_ascii_uppercase();

        while i + pat_len <= line_bytes.len() {
            let b = line_bytes[i];
            if b == p0_lower || b == p0_upper {
                let mut matched = true;
                for j in 1..pat_len {
                    let pb = pat_bytes[j];
                    let lb = line_bytes[i+j];
                    if lb != pb.to_ascii_lowercase() && lb != pb.to_ascii_uppercase() {
                        matched = false;
                        break;
                    }
                }
                if matched && line.is_char_boundary(i) && line.is_char_boundary(i + pat_len) {
                    result.push_str(&line[last_end..i]);
                    result.push_str(&line[i..i+pat_len].red().bold().to_string());
                    last_end = i + pat_len;
                    i += pat_len;
                    continue;
                }
            }
            i += 1;
        }
    } else {
        // Unicode fallback
        let search_pattern = pattern.to_lowercase();
        let pat_chars: Vec<char> = search_pattern.chars().collect();
        let mut char_indices = line.char_indices();

        while let Some((idx, _)) = char_indices.clone().next() {
            if idx < last_end {
                char_indices.next();
                continue;
            }

            let mut matched = true;
            let mut match_len_bytes = 0;
            let mut p_idx = 0;
            let mut sub_iter = char_indices.clone();

            while p_idx < pat_chars.len() {
                if let Some((_, c)) = sub_iter.next() {
                    match_len_bytes += c.len_utf8();
                    let mut c_lower = c.to_lowercase();
                    let mut lc_matched = true;

                    while let Some(lc) = c_lower.next() {
                        if p_idx < pat_chars.len() && lc == pat_chars[p_idx] {
                            p_idx += 1;
                        } else {
                            lc_matched = false;
                            break;
                        }
                    }
                    if !lc_matched {
                        matched = false;
                        break;
                    }
                } else {
                    matched = false;
                    break;
                }
            }

            if matched && p_idx == pat_chars.len() {
                result.push_str(&line[last_end..idx]);
                result.push_str(&line[idx..idx + match_len_bytes].red().bold().to_string());
                last_end = idx + match_len_bytes;

                while let Some((next_idx, _)) = char_indices.clone().next() {
                    if next_idx < last_end {
                        char_indices.next();
                    } else {
                        break;
                    }
                }
            } else {
                char_indices.next();
            }
        }
    }
    result.push_str(&line[last_end..]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_highlight_pattern() {
        colored::control::set_override(true);
        let line = "This is a Test Line for benchmarking the Test Pattern in a Test scenario. ";
        let pattern = "test";

        let result = highlight_pattern(line, pattern, true);
        assert!(result.contains("\u{1b}[1;31mTest\u{1b}[0m")); // red bold formatting

        let line = "🦀 world test!";
        let pattern = "world";
        let result = highlight_pattern(line, pattern, true);
        assert!(result.contains("\u{1b}[1;31mworld\u{1b}[0m"));
    }
}
