// im so lazy, implementing ratatui later
use std::{array, fmt::format, io::{self, Read, Write, stdin}};
use rand::{random, rngs, seq::SliceRandom};

fn main() {
    println!("Welcome to Hackjack!");
    let play = input("Enter?".to_string(), ["Y", "N"]);
    if play == "Y" {
        // TODO:
        let game = Game {
            money: 10,
        };
        game.round();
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

fn int_input(statement: String) -> u32 {
    // let mut satisfactory = false;
    let mut input: String = String::new();
    let number: u32;
    print!("{statement} > ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    number = input.trim().parse().unwrap();
    // let test: u32 = input.trim().parse().unwrap();  idk if i can use this later
    number
}

struct Game {
    money: u32,
}

#[derive(Clone)]
struct Card {
    value: u8,
    suit: String,
}

impl Game {
    fn run(&self) {
        // TODO:
        todo!();
    }

    fn round(&self) {
        let bet = int_input("How much would you like to bet?".to_string());

        let mut deck: Vec<Card> = Vec::new();
        let mut cards: Vec<Card> = Vec::new();

        for h in 2..=14 {
            deck.push(Card {value: h, suit: "H".to_string()});
        }
        for d in 2..=14 {
            deck.push(Card {value: d, suit: "D".to_string()});
        }
        for c in 2..=14 {
            deck.push(Card {value: c, suit: "C".to_string()});
        }
        for s in 2..=14 {
            deck.push(Card {value: s, suit: "S".to_string()});
        }
        let mut rng = rand::rng();

        deck.shuffle(&mut rng);

        // let mut counter = 0;

        // for card in deck {
        //     println!("The number is {} and the suit is {}", card.value, card.suit);
        //     counter += 1;
        // }

        // println!("The deck has {counter} cards.");

        let mut card_index = 0;
        cards.push(deck[card_index].clone());
        card_index += 1;
        cards.push(deck[card_index].clone());

        println!("{}", self.count_cards(&cards));
    }   

    fn count_cards (&self, cards: &Vec<Card>) -> String {
        let mut total_value: u8 = 0;
        let mut card_string: String = String::new();
        let mut aces = 0;
        let last_card = &cards[cards.len() - 1];
        let mut working_deck = cards.clone();
        working_deck.remove(cards.len() - 1);

        for card in working_deck {
            if card.value <= 10 {
                total_value += card.value;
            } else if card.value < 14 {
                total_value += 10;
            } else {
                aces += 1;
            }

            let mut card_str_value: String = String::new();

            if card.value <= 10 {
                card_str_value = card.value.to_string();
            } else if card.value == 11 {
                card_str_value = String::from("Jack");
            } else if card.value == 12 {
                card_str_value = String::from("Queen");
            } else if card.value == 13 {
                card_str_value = String::from("King");
            } else if card.value == 14 {
                card_str_value = String::from("Ace");
            }

            let mut card_str_suit: String = String::new();
            let heart_str = String::from("H");
            let diamond_str = String::from("D");
            let club_str = String::from("C");
            let spade_str = String::from("S");

            match &card.suit {
                heart_str => card_str_suit = String::from("Hearts"),
                diamond_str=> card_str_suit = String::from("Diamonds"),
                club_str => card_str_suit = String::from("Clubs"),
                spade_str => card_str_suit = String::from("spade_str")
            }

            card_string = format!("{card_string}, a {card_str_value} of {card_str_suit}");
            card_string = card_string[2..].to_string();  // idk how this works, i just tested indices until it did T-T
        }

        if last_card.value <= 10 {
                total_value += last_card.value;
            } else if last_card.value < 14 {
                total_value += 10;
            } else {
                aces += 1;
            }

        let mut card_str_value: String = String::new();

        if last_card.value <= 10 {
            card_str_value = last_card.value.to_string();
        } else if last_card.value == 11 {
            card_str_value = String::from("Jack");
        } else if last_card.value == 12 {
            card_str_value = String::from("Queen");
        } else if last_card.value == 13 {
            card_str_value = String::from("King");
        } else if last_card.value == 14 {
            card_str_value = String::from("Ace");
        }

        let mut card_str_suit: String = String::new();
        let heart_str = String::from("H");
        let diamond_str = String::from("D");
        let club_str = String::from("C");
        let spade_str = String::from("S");

        match &last_card.suit {
            heart_str => card_str_suit = String::from("Hearts"),
            diamond_str=> card_str_suit = String::from("Diamonds"),
            club_str => card_str_suit = String::from("Clubs"),
            spade_str => card_str_suit = String::from("spade_str")
        }

        card_string = format!("{card_string} and a {card_str_value} of {card_str_suit}");

        while aces > 0 {
            if (21 - total_value) >= 11 {
                total_value += 11;
            } else {
                total_value += 1;
            }
            aces -= 1;
        }

        let statement = format!("You have a {card_string}, resulting in a total of {total_value}.");

        statement
    }
}