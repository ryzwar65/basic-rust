use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess The Number!");
    loop {
        println!("Please input your guess.");
        let mut guess = String::new();
        let randomized_number = rand::rng().random_range(1..=100);
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        print!("You guessed: {guess}");
        println!("System number: {randomized_number}");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        match guess.cmp(&randomized_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        };
    }
}
