/*
This file implements the typical Cat function as found in Unix/Windows envs. 

Implements 3 different uses of cat:
    - cat -> returns empty terminal output
    - cat file1.txt file2.txt -> concatenates files from stdin.
    cat 
Created 4/6/2026
*/

use std::fs;
use crate::colours::{RED, RESET};

pub fn builtin_cat(args: &[&str], stdin: Option<String>) -> String {

    // Handle flags
    // -n  number each output line
    // -b  number non-blank lines only
    // -s  squeeze consecutive blank lines into one
    let mut number_lines = false;
    let mut number_nonblank = false;
    let mut squeeze_blank = false;
    let mut first_content_arg = 0;

    for arg in args.iter() {
        if arg.starts_with('-') && arg.len() > 1 {
            for ch in arg[1..].chars() {
                match ch {
                    'n' => number_lines = true,
                    'b' => number_nonblank = true,
                    's' => squeeze_blank = true,
                    _   => break,
                }
            }
            first_content_arg += 1;
        } else {
            break;
        }
    }

    // Update where the contents starts
    let file_args = &args[first_content_arg..];

    // CASE 1: No file arguments and no stdin — nothing to do
    if file_args.is_empty() && stdin.is_none() {
        return String::new();
    }

    // CASE 2: No file arguments but stdin exists — cat is acting as a pass-through
    // Common in pipelines: echo "hello" | cat
    // Just format and return the stdin content
    if file_args.is_empty() {
        let content = stdin.unwrap_or_default();
        // TODO: apply flags (number_lines, squeeze_blank) to content then return
        
        return format_output(content, number_lines, number_nonblank, squeeze_blank);
    }

    // CASE 3: One or more file arguments — read and concatenate each file in order
    // cat file1.txt file2.txt outputs file1 then file2 with no separator
    // If any file fails to open, print an error for that file but continue with the rest
    let mut combined = String::new();

    for file in file_args.iter() {
        match fs::read_to_string(file) {
            Ok(contents)  => combined.push_str(&contents),
            Err(e)        => {
                // Print error to stderr and continue — same behaviour as real cat
                eprintln!("{}cat: {}: {}{}", RED, file, e, RESET);
            }
        }
    }

    // TODO: apply flags to combined output then return
    format_output(combined, number_lines, number_nonblank, squeeze_blank)
}

// Applies any active flags to the final output string
fn format_output(content: String, number_lines: bool, number_nonblank: bool, squeeze_blank: bool) -> String {

    let mut result = String::new();
    let mut line_number = 1;
    let mut prev_was_blank = false;

    for line in content.lines() {
        let is_blank = line.trim().is_empty();

        // -s: if this and the previous line are both blank, skip this one
        if squeeze_blank && is_blank && prev_was_blank {
            continue;
        }

        // -n: number every line
        // -b: number only non-blank lines (-b takes priority over -n if both given)
        if number_nonblank && !is_blank {
            result.push_str(&format!("{:>6}\t{}\n", line_number, line));
            line_number += 1;
        } else if number_lines && !number_nonblank {
            result.push_str(&format!("{:>6}\t{}\n", line_number, line));
            line_number += 1;
        } else {
            result.push_str(&format!("{}\n", line));
        }

        prev_was_blank = is_blank;
    }

    result
}