/*
This is the main file that handles all control logic of the custom shell rustbucket. It handles user inputs, 
parsing and tokenizing the input to be read by the pipeline, implemented either through builtin functions or 
external commands. 

Created 4/06/2026.
*/


use std::io::{self, Write, BufRead};
use std::env;

mod builtins;
mod colours;
mod tokenize;
mod pipeline;
mod shell;

use crate::tokenize::{tokenize, Token};

fn main(){
    
    println!("Welcome to my custom rust shell, RustBucket!");

    println!(r"                 _   _                _        _   
               | | | |              | |      | |  
 _ __ _   _ ___| |_| |__  _   _  __| | _____| |_ 
| '__| | | / __| __| '_ \| | | |/ __| |/ / _ \ __|
| |  | |_| \__ \ |_| |_) | |_| | (__|   <  __/ |_ 
|_|   \__,_|___/\__|_.__/ \__,_|\___|_|\_\___|\__|");

    println!("This shell is optimized to run in Unix based systems. Basic functionality includes common built-in commands, 
as well as the ability to run external commands. To exit the shell, type 'exit'.");
    
    // Create shell state 
    let mut shell_state = shell::ShellState::new();
    
    loop {
        let input = read_input(&mut shell_state);

        if input.is_empty() {
            continue;
        }

        let input = input.trim();

        // Handle exit here as a special case since it needs to break the loop
        if input == "exit" {
            std::process::exit(0);
        }

        // Check for variable assignment before tokenizing — if it matches
        // KEY=value, store it and skip pipeline dispatch entirely.
        if let Some((key, value)) = parse_assignment(input) {
            shell_state.vars.insert(key, value);
            continue;
        }

        let segments: Vec<Vec<Token>> = tokenize(&input);
        pipeline::run_pipeline(segments, &mut shell_state);
    }
}

fn read_input(shell: &mut shell::ShellState) -> String {

    let stdin = io::stdin();
    let stdout = io::stdout();
    let root = env::current_dir().unwrap();
    
    // Change how the terminal command string is displayed. 
    if let Some(ps1) = shell.vars.get("PS1") {
        print!("{}", ps1);
    } else {
        print!("\x1B[32m<rustbucket>\x1B[0m \x1B[34m{}\x1B[0m: ", root.display());
    }
    stdout.lock().flush().unwrap();


    let mut input = String::new();
    stdin.lock().read_line(&mut input).unwrap();

    if input.trim().is_empty() {
        return String::new();
    }

    input
}


// Parses the input to support variable initialization inside the shell. 
fn parse_assignment(input: &str) -> Option<(String, String)> {
    // Split key, value around = if there is one.
    let (key, value) = input.trim().split_once('=')?;

    // Key must not be empty, contain no spaces, and only use valid identifier characters
    if key.is_empty() || key.contains(' ') {
        return None;
    }
    if !key.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }

    // Must start with alphabetical value instead of a digit. 
    if key.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }   

    // Strip surrounding double quotes from value if present
    let value = if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
        &value[1..value.len() - 1]
    } else {
        value
    };

    Some((key.to_string(), value.to_string()))
}