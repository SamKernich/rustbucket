/*
This file implements the grep function as found in Unix based shells. It is compatible with a 
variety of flag options. 
*/
use std::fs;
use crate::colours::{RED, YELLOW, RESET, BOLD};


pub fn builtin_grep(args: &[&str], stdin: Option<String>) -> String {

    // When piping, only pattern is required. Without piping, pattern + file are required.
    let min_args = if stdin.is_some() { 1 } else { 2 };
    if args.len() < min_args && !args[0].contains("--help") {
        return format!("{}Error: Not enough arguments. Usage: grep [options] <pattern> <file>{}\n", RED, RESET);
    }

    let mut flags = std::collections::HashSet::new();
    let mut positional: Vec<&str> = Vec::new();
    let mut end_of_flags = false;

    for arg in args {
        if *arg == "--" {
            end_of_flags = true;
            continue;
        }
        if !end_of_flags && arg.starts_with("--") {
            flags.insert(*arg);
        } else if !end_of_flags && arg.starts_with('-') {
            for ch in arg.chars().skip(1) {
                flags.insert(Box::leak(ch.to_string().into_boxed_str()));
            }
        } else {
            positional.push(arg);
        }
    }

    if flags.contains("--help") {
        return format!(
            "{}{}Grep: Usage: grep [options] <pattern> <file>{}\n  -i : case insensitive search\n  -v : invert match\n  -c : count matching lines\n  -w : match whole words only\n  -n : show line numbers\n  -l : only print filenames that match\n  -- : treat all following args as positional\n",
            BOLD, YELLOW, RESET
        );
    }

    let valid_short = ["i", "v", "c", "w", "n", "l"];
    let valid_long  = ["--help"];

    for flag in &flags {
        if flag.starts_with("--") {
            if !valid_long.contains(flag) {
                return format!("{}Error: Unknown flag '{}'. Use --help to check options.{}\n", RED, flag, RESET);
            }
        } else if !valid_short.contains(flag) {
            return format!("{}Error: Unknown flag '-{}'. Use --help to check options.{}\n", RED, flag, RESET);
        }
    }

    if positional.len() < min_args {
        return format!("{}Error: Expected <pattern> and <file> after flags.{}\n", RED, RESET);
    }

    let pattern  = positional[0];
    let filename = positional.get(1).copied(); // Option<&str>

    let contents = if let Some(piped) = stdin {
        piped
    } else {
        let f = filename.unwrap(); // safe because min_args check already ensured it exists
        match fs::read_to_string(f) {
            Ok(c)  => c,
            Err(e) => return format!("{}Error: Cannot read file '{}': {}{}\n", RED, f, e, RESET),
        }
    };

    let ignore_case  = flags.contains("i");
    let invert       = flags.contains("v");
    let count        = flags.contains("c");
    let whole_word   = flags.contains("w");
    let line_numbers = flags.contains("n");
    let files_only   = flags.contains("l");

    let results = search(&contents, pattern, ignore_case, invert, whole_word, line_numbers);

    if files_only {
        if !results.is_empty() {
            return format!("{:#?}\n", filename);
        }
        return String::new();
    } else if count {
        return format!("{}\n", results.len());
    } else {
        return results.join("\n") + "\n";
    }
}


/// Search: goes through every line in the file and checks to see if the substring exists in that line.
/// If it does, then append the line to the output.
/// 
/// 
/// 
fn search<'a>(
    contents: &'a str,
    pattern: &str,
    ignore_case: bool,
    invert: bool,
    whole_word: bool,
    line_numbers: bool,
) -> Vec<String> {
    
    // Convert input to lowercase if ignore case is true.
    let needle = if ignore_case { pattern.to_lowercase() } else { pattern.to_string() };

    contents
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let haystack = if ignore_case { line.to_lowercase() } else { line.to_string() };

            let matched = if whole_word {
                haystack.split_whitespace().any(|w| w == needle)
            } else {
                haystack.contains(&needle)
            };

            let matched = if invert { !matched } else { matched };

            if matched {
                if line_numbers {
                    Some(format!("{}: {}", i + 1, line))
                } else {
                    Some(line.to_string())
                }
            } else {
                None
            }
        })
        .collect()
}