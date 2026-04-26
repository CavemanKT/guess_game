use std::io;
use rand::Rng;
use std::cmp::Ordering;
use std::fs;
use std::path::Path;

fn main() {
    // generate a random number between 1 and 100
    let secret_number = rand::thread_rng().gen_range(1..=100);
    let mut tries = 0;
    let mut previous_guess: Option<u32> = None;

    let mut high_score = None;
    if Path::new("high_score.txt").exists() {
        if let Ok(content) = fs::read_to_string("high_score.txt") {
            if let Ok(score) = content.trim().parse::<u32>(){
                high_score = Some(score);
            }
        }
    }

    if let Some(score) = high_score {
        println!("High score: {}", score);
    } else {
        println!("No high score yet.");
    }

    println!("Enter a number between 1 and 100:");

    loop {
        println!("Guess the number!");

        let mut guess = String::new();


        io::stdin().read_line(&mut guess).expect("Failed to read input");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number.");
                continue; // go straight back to the top of the loop
            }
        };

        println!("You guessed: {}", guess);
        tries +=1 ;

        if tries == 10 {
            println!("You tried too much and lost!");
            println!("The secret number was {}", secret_number);
            break;
        }

        match guess.cmp(&secret_number) {
            Ordering::Less => {
                println!("Too small!");
                give_hint(guess, previous_guess, secret_number);
            }
            Ordering::Greater => {
                println!("Too big!");
                give_hint(guess, previous_guess, secret_number);
            }
            Ordering::Equal => {
                println!("You win!");
                println!("You took {} tries", tries);
                
                // update and save the high score if this run is better
                let is_new_record = match high_score {
                    Some(old) => tries < old,
                    None => true,
                };

                if is_new_record {
                    println!("New high score!");
                    high_score = Some(tries);
                    if let Err(e) = fs::write("high_score.txt", high_score.unwrap().to_string()) {
                        println!("Failed to save the high score: {}", e);
                    }
                }
                
                break; // exit the loop (game ends)

                
            }
        }

        previous_guess = Some(guess);
    }
}

fn give_hint(current: u32, previous: Option<u32>, secret: u32) {
    if let Some(prev) = previous{
        let current_distance = current.abs_diff(secret);
        let previous_distance = prev.abs_diff(secret);
        if current_distance < previous_distance {
            println!("it's getting warmer!");
        } else {
            println!("it's getting colder!");
        }
    }
}