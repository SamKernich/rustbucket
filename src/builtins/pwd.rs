/* 
Custom implementation of the command pwd. Rust library uses the current environment flag.
*/

use std::env;
use crate::colours::{RED,RESET};

pub fn builtin_pwd() -> String{
    match env::current_dir() {
        Ok(path) => format!("{}\n", path.display()),
        Err(e) => format!("{}pwd: {}{}", RED, e, RESET),
    }
}