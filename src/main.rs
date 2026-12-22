use evalexpr::*;
use std::{io::{self, Write}, vec};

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

fn get_evaluation(value: &String) -> Result<Value, EvalexprError> {
    return eval(value.as_str());
}

fn main() {

    let history: Vec<String> = vec![];
    let defined_variables: Vec<String> = vec![];
    

    loop {
        let mut user_input_original = String::new();
        input_with_context(&":".to_string(), &mut user_input_original);
        let user_input = user_input_original.trim().to_string();
        if user_input.is_empty() {
            continue
        }
        let expr = get_evaluation(&user_input);

        match expr {
            Ok(n) => println!("={}", &n.to_string()),
            Err(e) => {
                
                print!("{}\n", e.to_string())
            }
        };
    }

    
}
