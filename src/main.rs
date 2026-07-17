// im so lazy, implementing ratatui later
use std::{array, fmt::format, io::{self, Read, Write, stdin}};
use rand::{random, rngs, seq::SliceRandom};


fn main() {
    println!("Welcome to Hackjack!");
    let play = input("Enter?".to_string(), ["Y", "N"]);
    if play == "Y" {
        let mut game = Game {
            money: 500,
        };
        game.run();
    } else {
        println!("sigh...");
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
    value: u32,
    suit: String,
}

impl Game {
    fn run(&mut self) {
        let mut playing = true;
        while playing {
            self.round();
            if self.money <= 0 {
                println!("You ran out of money!");
                break;
            } 
            let mut play_again = String::new();
            play_again = input("Play Again?".to_string(), ["Y", "N"]);
            if play_again == "N" {
                playing = false;
            }
        }
        println!("Thank you for playing hackjack!");
    }

    fn round(&mut self) {
        let mut satisfactory = false;
        let mut bet: u32 = 0;
        while !satisfactory {
            println!("You have ${}.", self.money);
            bet = int_input("How much would you like to bet?".to_string());
            if bet <= self.money {
                satisfactory = true;
                break;
            }
            println!("You do not have that much money!");
        }
        self.money -= bet;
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

        let mut action = String::new();
        
        let mut finished = false;
        
        while !finished {
            action = input("Would you like to hit or stand?".to_string(), ["H", "S"]);
            if action == "H" {
                card_index += 1;
                cards.push(deck[card_index].clone());
                println!("{}", self.count_cards(&cards));

                let mut total_value = 0;
                let mut aces = 0;
                for card in &cards {
                    if card.value <= 10 {
                        total_value += card.value;
                    } else if card.value < 14 {
                        total_value += 10;
                    } else {
                        aces += 1;
                    }
                }   

                while aces > 0 {
                    if (21 - total_value) >= 11 {
                        total_value += 11;
                    } else {
                        total_value += 1;
                    }
                    aces -= 1;
                }

                if total_value > 21 {
                    println!("You went over 21!");
                    println!("You lost ${bet}!");
                    finished = true;
                }
            } else if action == "S" {
                let mut total_value = 0;
                let mut aces = 0;
                for card in &cards{
                    if card.value <= 10 {
                        total_value += card.value;
                    } else if card.value < 14 {
                        total_value += 10;
                    } else {
                        aces += 1;
                    }
                }

                while aces > 0 {
                    if (21 - total_value) >= 11 {
                        total_value += 11;
                    } else {
                        total_value += 1;
                    }
                    aces -= 1;
                }

                println!("{}", self.count_cards(&cards));
                println!("Now for the dealer's turn!");
                
                card_index += 1;
                let mut dealer_cards = Vec::new();
                dealer_cards.push(deck[card_index].clone());
                card_index += 1;
                dealer_cards.push(deck[card_index].clone());
                let mut dealer_string = self.count_cards(&dealer_cards);
                dealer_string = dealer_string[3..].to_string();
                println!("{}", format!("They{}", dealer_string));

                let mut total_value: u32 = 0;
                let mut aces = 0;
                for card in &dealer_cards {
                    if card.value <= 10 {
                        total_value += card.value;
                    } else if card.value < 14 {
                        total_value += 10;
                    } else {
                        aces += 1;
                    }
                }

                while aces > 0 {
                    if (21 - total_value) >= 11 {
                        total_value += 11;
                    } else {
                        total_value += 1;
                    }
                    aces -= 1;
                }

                if total_value < 16 {
                    card_index += 1;
                    dealer_cards.push(deck[card_index].clone());
                    println!("The dealer pulls another card!");
                    println!("{}", self.count_cards(&dealer_cards));
                }

                total_value = 0;
                aces = 0;
                for card in &dealer_cards {
                    if card.value <= 10 {
                        total_value += card.value;
                    } else if card.value < 14 {
                        total_value += 10;
                    } else {
                        aces += 1;
                    }
                }

                while aces > 0 {
                    if (21 - total_value) >= 11 {
                        total_value += 11;
                    } else {
                        total_value += 1;
                    }
                    aces -= 1;
                }

                let mut player_value = 0;
                for card in &cards {
                    if card.value <= 10 {
                        player_value += card.value;
                    } else if card.value < 14 {
                        player_value += 10;
                    } else {
                        aces += 1;
                    }
                }

                while aces > 0 {
                    if (21 - player_value) >= 11 {
                        player_value += 11;
                    } else {
                        player_value += 1;
                    }
                    aces -= 1;
                }

                if total_value > 21 {
                    println!("The dealer busted!");
                    println!("You win ${bet}!");
                    self.money += (bet * 2);
                } else if player_value > total_value {
                    println!("You win!");
                    println!("You win ${bet}!");
                    self.money += (bet * 2);
                } else if total_value >= player_value {
                    println!("You lost, so you lose ${bet}!");
                }
                finished = true;
            }
        }
    }   

    fn count_cards (&self, cards: &Vec<Card>) -> String {
        let mut total_value: u32 = 0;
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

            card_string = format!("{card_string}, {card_str_value} of {card_str_suit}");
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

        card_string = format!("{card_string}, and a {card_str_value} of {card_str_suit}");

        while aces > 0 {
            if (21 - total_value) >= 11 {
                total_value += 11;
            } else {
                total_value += 1;
            }
            aces -= 1;
        }

        card_string = card_string[2..].to_string();  // idk how this works, i just tested indices until it did T-T
        let statement = format!("You have a {card_string}, resulting in a total of {total_value}.");

        statement
    }
}
