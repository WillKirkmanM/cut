use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    let mut delimiter = '\t'; // cut's default delimiter is a tab
    let mut fields: Vec<usize> = Vec::new();
    let mut file_paths: Vec<String> = Vec::new();

    // 1. Parse command-line arguments manually
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-d" => {
                if i + 1 < args.len() {
                    delimiter = args[i + 1].chars().next().unwrap_or('\t');
                    i += 1;
                }
            }
            "-f" => {
                if i + 1 < args.len() {
                    fields = parse_fields(&args[i + 1]);
                    i += 1;
                } else {
                    eprintln!("cut: option requires an argument -- f");
                    process::exit(1);
                }
            }
            _ => {
                // Any argument not tied to a flag is treated as a file path
                file_paths.push(args[i].clone());
            }
        }
        i += 1;
    }

    if fields.is_empty() {
        eprintln!("usage: cut -f list [-d delim] [file ...]");
        process::exit(1);
    }

    // 2. Route to standard input or file readers
    if file_paths.is_empty() {
        let stdin = io::stdin();
        process_reader(stdin.lock(), delimiter, &fields);
    } else {
        for path in file_paths {
            match File::open(&path) {
                Ok(file) => process_reader(BufReader::new(file), delimiter, &fields),
                Err(e) => eprintln!("cut: {}: {}", path, e),
            }
        }
    }
}

/// Parses a comma-separated list of 1-indexed fields into 0-indexed vectors
fn parse_fields(field_str: &str) -> Vec<usize> {
    let mut parsed: Vec<usize> = field_str
        .split(',')
        .filter_map(|s| s.parse::<usize>().ok())
        .filter(|&n| n > 0)     // cut is 1-indexed, ignore 0s or errors
        .map(|n| n - 1)         // convert to 0-indexed for Rust arrays
        .collect();
    
    parsed.sort_unstable(); // Ensure fields print in order
    parsed.dedup();         // Remove duplicates like -f 1,1
    parsed
}

/// Reads lines, splits them by the delimiter, and prints the requested fields
fn process_reader<R: BufRead>(reader: R, delim: char, fields: &[usize]) {
    for line_result in reader.lines() {
        if let Ok(line) = line_result {
            let parts: Vec<&str> = line.split(delim).collect();
            
            // Standard cut behavior: if the line doesn't contain the delimiter, print the whole line
            if parts.len() == 1 {
                println!("{}", line);
                continue;
            }

            let mut output = Vec::new();
            for &f in fields {
                if f < parts.len() {
                    output.push(parts[f]);
                }
            }
            
            println!("{}", output.join(&delim.to_string()));
        }
    }
}