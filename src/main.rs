use evalexpr::*;
use std::io::{self, Write};

fn print_n_flush(print_value: &String) {
    print!("{}", print_value);
    io::stdout().flush().expect("Flush failed");
}

fn input(inp: &mut String) {
    io::stdin().read_line(inp).expect("Error");
}

fn input_with_context(print_value: &String, inp: &mut String) {
    print_n_flush(print_value);
    input(inp)
}

fn main() {
    let mut user_input_original = String::new();
    let mut user_input: String;

    input_with_context(&":".to_string(), &mut user_input_original);
    user_input = user_input_original.trim().to_string();
    
    let expr = eval(&user_input.as_str());
    let value = match  expr {
        Ok(n) => &n.to_string(),
        Err(_) => &"eval error".to_string()
    };

    println!("expr : {}", value);
}
