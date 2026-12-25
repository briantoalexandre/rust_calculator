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

    let mut history: Vec<String> = vec![];
    let mut history_value: String = String::new();
    //let defined_variables: Vec<String> = vec![];

    
    loop {
        let mut user_input_original = String::new();

        let user_input: String;
        if history_value.is_empty() {
            input_with_context(&":".to_string(), &mut user_input_original);
            user_input = user_input_original.trim().to_string();
        } else {
            user_input = history_value.clone();
            history_value = String::new();
        }

        if user_input.is_empty() {
            continue
        }
        let expr = get_evaluation(&user_input);

        match expr {
            Ok(n) => {
                println!("={}", &n.to_string());
                
                history.push(user_input.clone());
            },
            Err(e) => {
                match user_input.as_str() {
                    "history" => {
                        if !history.is_empty() {
                            println!("{}", history.iter().enumerate()
                                .map(|(n, x)| vec![n.to_string(), x.to_string()].join(" "))
                                .collect::<Vec<_>>().join("\n"))
                        } else {
                            println!("history is empty");
                        }
                    },

                    character if character.starts_with("!") => {
                        if !history.is_empty() {
                            let is_valid = match &user_input[1..].parse::<usize>() {
                                Ok(_) => true,
                                Err(_) => false,
                            };
                            if is_valid {
                                let index: usize = user_input[1..].parse::<usize>().unwrap();
                                if (0..history.len()).contains(&index) {
                                    history_value = history.get(index).unwrap().to_string();
                                } else {
                                    println!("Doesn't exist");
                                }
                            } else if &user_input == "!!" {
                                    history_value = history.get(history.len()-1).unwrap().to_string();
                            } else {
                                println!("Invalid");
                            }
                        } else {
                            println!("history is empty");
                        }
                    },

                    _ => println!("{}", e.to_string())
                }
            }
        };
    }

    
}
