// im so lazy, implementing ratatui later
use std::{array, fmt::format, io::{self, Read, Write, stdin}};

fn main() {
    println!("Welcome to Hackjack!");
    let play = input("Enter?".to_string(), ["Y", "N"]);
    if play == "Y" {
        // TODO:
        println!("game");
    } else {
        // TODO:
        println!("noooooo");
    }
}

fn input(statement: String, options: [&str; 2]) -> String {
    let mut options_combined: String = String::from("");
    for option in options {
        options_combined = format!("{options_combined}/{option}", );
    }
    options_combined.remove(0);
    options_combined = format!("({options_combined})");
    let mut satisfactory = false;
    let mut input: String = String::new();
    while !satisfactory {
        print!("{statement} {options_combined} > ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        input = input.to_uppercase();
        if options.contains(&input.as_str().trim()) {
            satisfactory = true;
        } else {
            println!("Could not read input! Please try again!");
        }
    }
    return input.trim().to_string();
}

fn game () {
    todo!();
}