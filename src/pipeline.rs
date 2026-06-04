/*
This file processes the tokenized format of the users input terminal command. 
It parses the tokens to check for any redirects or pipes, separating arguments based on this. 

The output from the pipeline feeds into builtin.rs to run either builtin commands or external commands. 
*/

use crate::builtins::{CommandResult, dispatch};
use crate::shell::ShellState;
use std::collections::HashMap;
use crate::tokenize::{RedirectInfo, Token, extract_redirects};


/*
This function handles the main logic with parsing the tokenised input and sending it to be handled by either
a builtin function or to an external command.
*/
pub fn run_pipeline(segments: Vec<Vec<Token>>, state: &mut ShellState) {

    // Carry defines if an output should be carried forward into the next piped command
    let mut carry: Option<String> = None;   
    let mut last_redirects: Option<RedirectInfo> = None;    // If there was a redirect
    let segment_count = segments.len();

    // Goes through every segment to extract any redirects, resolve the token vector into a string,
    // and execute it, carrying output forward into the next segment's stdin.
    for (i, segment) in segments.into_iter().enumerate() {

        let is_last = i == segment_count - 1;   // Checks if at the last command

        // Extracts any redirects from the segment of arguments
        let (clean_tokens, redirects) = extract_redirects(segment);

        // Resolves the clean token vector into a string, evaluating any potential env variables in the args.
        let resolved = resolve(clean_tokens, state);
        let args: Vec<&str> = resolved.iter().map(|s| s.as_str()).collect();    // Collects and maps as a string vector

        // Dispatches the command/args to either a builtin or external funciton.
        let dispatch_output: CommandResult = dispatch(&args, carry.take());

        // Strip ANSI between segments so formatting codes don't corrupt piped data,
        // but preserve escape sequences on the final segment so they reach the terminal.
        carry = if is_last {
            Some(dispatch_output.output)
        } else {
            Some(strip_ansi(&dispatch_output.output))
        };
        last_redirects = Some(redirects);

        // Update the exit code of the command
        state.last_exit_code = dispatch_output.exit_code
    }

    // Handle final output — write to file or print to terminal
    if let Some(output) = carry {
        if let Some(redirects) = last_redirects {
            if let Some(file) = redirects.stdout_file {
                if redirects.append {
                    use std::fs::OpenOptions;
                    use std::io::Write;
                    let mut f = OpenOptions::new().append(true).create(true).open(&file).unwrap();
                    write!(f, "{}", output).unwrap();
                } else {
                    std::fs::write(&file, output).unwrap();
                }
                return;
            }
        }
        print!("{}", output);
    }
}

// Resolves a Token input into a string, handling any $user variables that may exist
fn resolve(clean_tokens: Vec<Token>, state: &mut ShellState) -> Vec<String> {
    clean_tokens.into_iter().map(|token| {
        match token {
            Token::Word(s)         => expand_vars(&s, state), 
            Token::DoubleQuoted(s) => expand_vars(&s, state),
            Token::SingleQuoted(s) => s, 
            _                      => String::new()
        }
    }).collect()
}

// Expands any user variables in the input stirng.
fn expand_vars(s: &str, state: &mut ShellState) -> String {
    
    let vars: &HashMap<String, String> = &state.vars;
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '$' {

            // Special case: $? expands to the last exit code
            if chars.peek() == Some(&'?') {
                chars.next(); // consume the '?'
                result.push_str(&state.last_exit_code.to_string());
                continue;
            }

            let mut var_name = String::new();
            
            while let Some(&next) = chars.peek() {
                if next.is_alphanumeric() || next == '_' {
                    var_name.push(next);
                    chars.next();
                } else {
                    break;
                }
            }
            
            let env_val = std::env::var(&var_name).unwrap_or_default();
            let value = vars.get(&var_name)
                .map(|s| s.as_str())
                .unwrap_or(env_val.as_str());
            
            result.push_str(value);

        } else {
            result.push(c);
        }
    }

    result
}

// removes any terminal formatting encoded into the string, so the commands act purely on the string.
fn strip_ansi(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // skip until 'm'
            for ch in chars.by_ref() {
                if ch == 'm' { break; }
            }
        } else {
            result.push(c);
        }
    }
    result
}