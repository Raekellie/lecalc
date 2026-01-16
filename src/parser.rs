#[derive(Debug, PartialEq)]
enum Operator {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Exponentiation,
}
#[derive(Debug, PartialEq)]
enum Parenthesis {
    Open,
    Close,
}

#[derive(Debug, PartialEq)]
enum Token {
    Number(f32),
    Operator(Operator),
    Parenthesis(Parenthesis),
}
impl Token {
    fn from_str(s: &str) -> Option<Token> {
        match s {
            "+" => Some(Token::Operator(Operator::Addition)),
            "-" => Some(Token::Operator(Operator::Subtraction)),
            "*" => Some(Token::Operator(Operator::Multiplication)),
            "/" => Some(Token::Operator(Operator::Division)),
            "^" => Some(Token::Operator(Operator::Exponentiation)),
            "(" => Some(Token::Parenthesis(Parenthesis::Open)),
            ")" => Some(Token::Parenthesis(Parenthesis::Close)),
            _ => {
                if let Ok(num) = s.parse::<f32>() {
                    Some(Token::Number(num))
                } else {
                    None
                }
            }
        }
    }
}

fn tokenize(s: &str) -> Vec<Token> {
    const DIGITS: &str = "0123456789,.";

    let mut wip = String::new();
    let mut tokens: Vec<Token> = Vec::new();
    let mut last_was_number = false;

    for c in s.chars() {
        if DIGITS.contains(c) {
            wip.push(c);
            last_was_number = true;
        } else {
            // Accept `wip` now, as changing type implies the previous is complete
            if !wip.is_empty() && let Some(t) = Token::from_str(&wip) {
                wip.clear();
                tokens.push(t);
            }

            // Now handle the current char
            if let Some(t) = Token::from_str(&c.to_string()) {
                // Handle the special case: the subtract symbol just after another operator means negative number
                if !last_was_number && t == Token::Operator(Operator::Subtraction) {
                    // Add in the symbol to `wip` so as to make the next token a negative number
                    wip.push('-');
                } else {
                    tokens.push(t);
                }
            } else {
                println!("Invalid: {}", c);
            }

            last_was_number = false;
        }
    }
    // Push and accept the leftover digits, if any
    if let Some(t) = Token::from_str(&wip) {
        wip.clear();
        tokens.push(t);
    }

    tokens
}


// Shunting Yard Algorithm
fn parse_into_rpn(tokens: Vec<Token>) {
    let mut operator_stack: Vec<Operator> = Vec::new();
    let mut output_rpn: Vec<Token> = Vec::new();

    todo!();
}

pub fn calculate(input: String) -> Result<f32, String> {
    let tokens = tokenize(input.as_str());
    dbg!(tokens);
    todo!()
}
