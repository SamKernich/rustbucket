/*
This file uses the wttr.in API to display in the terminal the weather of a particular location. 
https://github.com/chubin/wttr.in -> Github of API wttr.in original.

Created 02/06/2026.
*/

use std::process::Command;
use crate::colours::{RED,RESET};


// Calls public APP wttr.in to display the weather in a location. 
pub fn builtin_weather(args: &[&str]) -> String {

    if args.is_empty() {
        return format!("{}weather: No location provided. Usage: weather [location]{}\n", RED, RESET);
    }

    let location = args.join("+");
    let url = format!("wttr.in/{}", location);
    
    let output = Command::new("curl")
        .arg(url)
        .output();

    match output {
        Ok(o)  => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(e) => format!("{}weather: failed to run curl: {}{}\n", RED, e, RESET),
    }
}