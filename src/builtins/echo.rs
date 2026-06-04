/* 
Basic implementation of the UNix command echo. Currently only prints the input, more 
functions are required to optimize the usage of echo.

Created 02/06/2026
*/

pub fn builtin_echo(args: &[&str], stdin: Option<String>) -> String {

    // Handle flags associated with the input arguments. Separates flags from contents. 
    let mut newline = true;
    let mut interpret_escapes = false;
    let mut first_content_arg = 0;

    // Iterate through arguments to check for flags. If they exist, set bools to true/false, else breaks.
    for (_, arg) in args.iter().enumerate() {
        
        if arg.starts_with('-') && arg.len() > 1 {
            for char in arg[1..].chars() {
                match char {
                    'n' => newline = false,
                    'e' => interpret_escapes = true,
                    _ => break
                }
            }
            first_content_arg += 1;

        } else {
            break
        }
    }

    // Determine what content to output to echo, either stdin from previous pipeline, or the contents in the argument.
    let content: String = if first_content_arg < args.len() {
        args[first_content_arg..].join(" ")
    } else if let Some(input) = stdin {
        input
    } else {
        String::new()
    };

    // Handles any \ characters in the string that are meant to be interpreted and formatted by echo.
    let output: String = if interpret_escapes {
        let mut result = String::new();
        let mut chars = content.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.peek() {
                    Some('n')  => { result.push('\n');  chars.next(); },
                    Some('t')  => { result.push('\t');  chars.next(); },
                    Some('r')  => { result.push('\r');  chars.next(); },
                    Some('\\') => { result.push('\\');  chars.next(); },
                    Some('a')  => { result.push('\x07'); chars.next(); },
                    Some('b')  => { result.push('\x08'); chars.next(); },
                    // Unrecognised escape — keep both characters as-is
                    _ => { result.push('\\'); },
                }
            } else {
                result.push(ch);
            }
        }
        result
        } else {
            content
        };

    // STEP 4: Append newline unless -n was given
    if newline {
        format!("{}\n", output)
    } else {
        output
    }
}
