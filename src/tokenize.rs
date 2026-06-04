/*
This file handles the parsing and tokenizing of the input string collected from the command line. 
It splits the string into different tokens, words, double quotes, etc, to make it easier for 
builtin commands like echo and cat to parse the input and perform a function.

Created 3/6/2026.
*/

#[derive(Debug)]
pub enum Token {
    Word(String),         // plain unquoted text
    SingleQuoted(String), // '...'
    DoubleQuoted(String), // "..."
    Pipe,                 // |
    RedirectOut,          // >
    RedirectAppend,       // >>
    RedirectIn,           // 
}
/*
This function takes in the raw user string as input and breaks it up into tokens
following the above enum.

Then, another function is called to split the string of tokens into segments if there exists the pipe command, 
streaming two separate commands together.
*/
pub fn tokenize(input: &str) -> Vec<Vec<Token>> {
    
    // Create iterable values and empty vectors to append results. 
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut chars = input.chars().peekable();

    #[derive(PartialEq)]
    enum LexState {
        Normal,
        InWord,
        InDoubleQuote,
        InSingleQuote,
    }

    let mut state = LexState::Normal;

    // Helper closure to flush current buffer into tokens
    let flush = |state: &LexState, current: &mut String, tokens: &mut Vec<Token>| {
        if !current.is_empty() {
            match state {
                LexState::InWord        => tokens.push(Token::Word(current.drain(..).collect())),
                LexState::InDoubleQuote => tokens.push(Token::DoubleQuoted(current.drain(..).collect())),
                LexState::InSingleQuote => tokens.push(Token::SingleQuoted(current.drain(..).collect())),
                LexState::Normal        => {}
            }
        }
    };

    // Iterate through each character in the input string.
    // When entering a new state, flush the current to the tokens vector and begin new token.
    while let Some(ch) = chars.next() {
        match (&state, ch) {

            // Double Quote input
            (LexState::Normal | LexState::InWord, '"') => {
                flush(&state, &mut current, &mut tokens);
                state = LexState::InDoubleQuote;
            }

            // Exiting Double Quote
            (LexState::InDoubleQuote, '"') => {
                tokens.push(Token::DoubleQuoted(current.drain(..).collect()));
                state = LexState::Normal;
            }

            // In single quote
            (LexState::Normal | LexState::InWord, '\'') => {
                flush(&state, &mut current, &mut tokens);
                state = LexState::InSingleQuote;
            }

            // Leaving single quote
            (LexState::InSingleQuote, '\'') => {
                tokens.push(Token::SingleQuoted(current.drain(..).collect()));
                state = LexState::Normal;
            }

            // Pipe (outside of quotes)
            (LexState::Normal | LexState::InWord, '|') => {
                flush(&state, &mut current, &mut tokens);
                tokens.push(Token::Pipe);
                state = LexState::Normal;
            }

            // Redirect >> or >
            (LexState::Normal | LexState::InWord, '>') => {
                flush(&state, &mut current, &mut tokens);
                if chars.peek() == Some(&'>') {
                    chars.next(); // consume second >
                    tokens.push(Token::RedirectAppend);
                } else {
                    tokens.push(Token::RedirectOut);
                }
                state = LexState::Normal;
            }

            // Redirect <
            (LexState::Normal | LexState::InWord, '<') => {
                flush(&state, &mut current, &mut tokens);
                tokens.push(Token::RedirectIn);
                state = LexState::Normal;
            }

            // Whitespace outside of quotes.
            (LexState::Normal | LexState::InWord, ' ' | '\t') => {
                flush(&state, &mut current, &mut tokens);
                state = LexState::Normal;
            }

            // Any char outside of quotes, start a word
            (LexState::Normal, c) => {
                state = LexState::InWord;
                current.push(c);
            }

            // any char inside quotes, accumulate.
            (_, c) => {
                current.push(c);
            }
        }
    }

    // Flush anything remaining at end of input
    if !current.is_empty() {
        match state {
            LexState::InWord        => tokens.push(Token::Word(current)),
            LexState::InDoubleQuote => {
                eprintln!("Error: unterminated double quote");
            }
            LexState::InSingleQuote => {
                eprintln!("Error: unterminated single quote");
            }
            LexState::Normal => {}
        }
    }

    // Split the tokens into segments based on pipes. 
    split_on_pipes(tokens)
}


/*
This function splits the string of tokens around the pipe (|) (if it exists). Returns a vector of Token vectors. 
*/
fn split_on_pipes(tokens: Vec<Token>) -> Vec<Vec<Token>> {

    // Creates empty segment and current vector, to append segments/token values to. 
    let mut segment = Vec::new();
    let mut current = Vec::new();
    
    // Match the token based on its struct type, and if it is a pipe, split and return.
    for token in tokens {
        
        match token {
            Token::Pipe => {
                segment.push(current);
                current = Vec::new();
            },
            _ => {
                current.push(token)
            }
        };
    }

    // If there is still some value left in current, push it to the last segment.
    if !current.is_empty() {
        segment.push(current);
    }

    segment
}

pub struct RedirectInfo {
    pub stdin_file:  Option<String>,
    pub stdout_file: Option<String>,
    pub append:      bool,
}

/*
This function extracts redirects >, <, >> from the segment of incoming string of tokens. 
It returns the altered vector (removing redirects) and a redirectinfo struct, giving information about a stdin,stdou and append
if it is needed for that command.
*/
pub fn extract_redirects(tokens: Vec<Token>) -> (Vec<Token>, RedirectInfo) {

    // Create a blank value for the RedirectInfo struct
    let mut file = RedirectInfo {
        stdin_file: None,
        stdout_file: None,
        append: false,
    };

    // State possibilities of the token
    enum Redirect {
        In,
        Out,
        Neither, 
        Append
    }

    // Create state variable and new vector variables 
    let mut state: Redirect = Redirect::Neither;
    let mut out_tokens: Vec<Token> = Vec::new();

    // Iterate through every token in the incoming segment, separating on redirects and pushing to new vector all other 
    // tokens.
    for token in tokens {
        match (&state, token) {
            // seeing a redirect operator — just update state
            (_, Token::RedirectOut)    => { state = Redirect::Out; }
            (_, Token::RedirectAppend) => { state = Redirect::Append; file.append = true; }
            (_, Token::RedirectIn)     => { state = Redirect::In; }

            // seeing a word while expecting a filename — store it, reset state
            (Redirect::Out | Redirect::Append, Token::Word(s)) => {
                file.stdout_file = Some(s);
                state = Redirect::Neither;
            }
            (Redirect::In, Token::Word(s)) => {
                file.stdin_file = Some(s);
                state = Redirect::Neither;
            }

            // normal token — keep it in the clean output
            (_, token) => { out_tokens.push(token); }
        }
    }

    (out_tokens, file)

}