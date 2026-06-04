/*
Shell state struct will hold any user and env variables created during the lifetime of the shell, which are stored in 
hash map and passed to functions that can read, write these state variables. 

Variables will work in the same style as bash; must be capitalized, as they are case sensitive. Can set a variable in terminal as
KEY=value. This stores it in the OS process, so it can be duplicated and accessed by child processes (such as grep or echo). 

*/
use std::collections::HashMap;
use std::env;

pub struct ShellState {
    pub vars:            HashMap<String, String>,
    pub last_exit_code:  i32,
}
impl ShellState {
    pub fn new() -> Self {
        let mut vars = HashMap::new();

        // Alias common Unix variable names to their Windows equivalents so
        // that $HOME, $USER, $HOSTNAME work alongside $USERPROFILE etc.
        if let Ok(v) = env::var("USERPROFILE") { vars.insert("HOME".into(),     v); }
        if let Ok(v) = env::var("USERNAME")    { vars.insert("USER".into(),     v); }
        if let Ok(v) = env::var("COMPUTERNAME"){ vars.insert("HOSTNAME".into(), v); }

        ShellState {
            vars,
            last_exit_code: 0,
        }
    }
}
