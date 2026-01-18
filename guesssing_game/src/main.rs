use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    loop {
        let random_number = rand::thread_rng().gen_range(1..=100);

        println!("Guess the number:");

        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read input");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&random_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You won!");
                break;
            }
        }

        println!("You guessed: {}", guess);
        println!("Correct number: {}", random_number);
    }
}
