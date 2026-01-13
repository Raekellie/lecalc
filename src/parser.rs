enum Operator {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Exponentiation,
}
impl Operator {
    fn precedence(&self) -> i32 {
        match *self {
            Operator::Addition => 1,
            Operator::Subtraction => 1,
            Operator::Multiplication => 2,
            Operator::Division => 2,
            Operator::Exponentiation => 3,
        }
    }
    fn operate(&self, left: f32, right: f32) -> Result<f32, &'static str> {
        match *self {
            Operator::Addition => Ok(left + right),
            Operator::Subtraction => Ok(left - right),
            Operator::Multiplication => Ok(left * right),
            Operator::Division => {
                if right == 0.0 {
                    Err("Division by zero")
                } else {
                    Ok(left / right)
                }
            }
            Operator::Exponentiation => Ok(left.powf(right)),
        }
    }
}

enum Token {
    Number(f32),
    Operator(Operator),
    ParenthesisOpen,
    ParenthesisClose,
}

fn parse(input: String) {
    todo!();
}

pub fn calculate(input: String) -> Result<f32, &'static str> {
    // Test the error handling
    match input.as_str() {
        "yay" => Ok(0.0),
        "nope" => Err("Test error"),
        _ => Err("Other"),
    }
}
