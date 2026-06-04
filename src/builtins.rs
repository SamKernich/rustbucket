/*
This file contains functionality for basic built-in command like functions, such as cd, pwd, and exit. 
When the main loop parses the input, this function is called to see if the function exists, and if so returns the result. 
If the command is not a built-in, main code goes to execute it as an external command.

Created 2/6/2026. 
*/

mod ls;
mod cd;
mod echo;
mod pwd; 
mod weather;
mod grep;
mod cat;
mod sysinfo;

use std::process::{Stdio, Command};
use std::io;
use crate::colours::{RESET, BOLD, YELLOW};


// If the command passed to the function is a built-in, execute and return true. 
// Otherwise, return false, indicating either invalid command or should be executed as an external command.
pub struct CommandResult {
    pub output:    String,
    pub exit_code: i32,
}

// Dispatches the string of arguments to this function to match which command should be executed by the shell. 
// returns a CommandResult struct, that will update the exit_code status for that command in the pipeline file. 
pub fn dispatch(args: &[&str], stdin: Option<String>) -> CommandResult {

    // Define initial command struct, with output "" and exit_code 1 (failure)
    let mut command_result =CommandResult{
        output: String::new(), 
        exit_code: 0
    };

    if args.is_empty() {
        command_result.exit_code = 1;
        return command_result
    }

    // Check the command type and run the builtin or external command.
    match args[0] {
        "cd"      => {
            command_result.output = cd::builtin_cd(args);
        },
        "pwd"     => {
            command_result.output = pwd::builtin_pwd();
        },
        "echo"    => {
            command_result.output = echo::builtin_echo(&args[1..], stdin);
        },
        "ls"      => {
            command_result.output = ls::builtin_ls(&args[1..]);
        },
        "grep"    => {
            command_result.output = grep::builtin_grep(&args[1..], stdin);
        },

        "weather" => {
            command_result.output = weather::builtin_weather(&args[1..]);
        },

        "cat" => {
            command_result.output = cat::builtin_cat(&args[1..], stdin);
        },

        "sysinfo" => {
            command_result.output = sysinfo::builtin_sysinfo(&args[1..]);
        },

        "clear"   => {
            command_result.output = "\x1B[2J\x1B[3J\x1B[1;1H".to_string();
        },
        "help"    => {
            let logo = r"                 _   _                _        _   
               | | | |              | |      | |  
 _ __ _   _ ___| |_| |__  _   _  __| | _____| |_ 
| '__| | | / __| __| '_ \| | | |/ __| |/ / _ \ __|
| |  | |_| \__ \ |_| |_) | |_| | (__|   <  __/ |_ 
|_|   \__,_|___/\__|_.__/ \__,_|\___|_|\_\___|\__|";

            command_result.output = format!(
                "{}\n\n{}{}Built-in commands:{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n",
                logo,
                BOLD, YELLOW, RESET,
                "cd [dir]  - Change the current directory.",
                "pwd       - Print the current working directory.",
                "echo      - Print the provided arguments.",
                "clear     - Clear the terminal screen.",
                "cat       - Display file, concatenate two files.",
                "sysinfo   - Display system information: CPU, memory, disk usage.",
                "grep      - Find a string pattern in text or a file.",
                "help      - Display this help message.",
                "exit      - Exit the shell.",
            );
        },

        "exit" => std::process::exit(0),
        _      => {
            let ext = run_external(args[0], &args[1..], stdin);
            command_result.output    = ext.output;
            command_result.exit_code = ext.exit_code;
        }
    } 

    command_result
}

fn run_external(command: &str, args: &[&str], stdin: Option<String>) -> CommandResult {
    
    let mut command_result = CommandResult {
        output: String::new(),
        exit_code:  0
    };

    let child = if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", command])
            .args(args)
            .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::inherit() })
            .stdout(Stdio::piped())
            .spawn()
    } else {
        Command::new(command)
            .args(args)
            .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::inherit() })
            .stdout(Stdio::piped())
            .spawn()
    };

    match child {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            command_result.output = format!("{}: command not found\n", command);
            command_result.exit_code = 1;
            return command_result
        },
        Err(e) => {
            command_result.output = format!("error: {}\n", e);
            command_result.exit_code = 1;
            return command_result
        },

        Ok(mut child) => {
            if let Some(input) = stdin {
                if let Some(mut handle) = child.stdin.take() {
                    use std::io::Write;
                    let _ = handle.write_all(input.as_bytes());
                }
            }

            match child.wait_with_output() {
                Ok(output) => {
                    command_result.output = String::from_utf8_lossy(&output.stdout).to_string();
                },
                Err(e)     => {
                    command_result.output = format!("error: {}\n", e);
                }
            }
        }
    }
    command_result
}