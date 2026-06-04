/* 
Custom implementation of the classic "cd" command. Uses rust library to map the environment variable for the incoming path

Created 02/06/2026
*/

use std::env;
use crate::colours::{RED, RESET};

pub fn builtin_cd(args: &[&str]) -> String {
    
    // args[0] is "cd" itself, so the path is args[1].
    // If no path given, fall back to the home directory.
    let path = match args.get(1) {
        Some(p) => p.to_string(),
        None => env::var("USERPROFILE")
                    .or_else(|_| env::var("HOME"))
                    .unwrap_or_else(|_| String::from("/")),
    };


    if let Err(e) = env::set_current_dir(&path) {
        eprintln!("{}cd: {}: {}{}", RED, path, e, RESET);
    }
    String::new()
}