use std::{cmp::Ordering, io::{self, stdin, Write}};
use rand::Rng;

fn main() {
    println!("Welcome to the Guessing Game!");
    println!("I am thinking of a number between 1 to 100.");
    println!("Type a number to guess, or type 'quit' to leave the game.\n");

    //generating a secret number
    let secret_number: u32 = rand::thread_rng().gen_range(1..=100);

    let mut input = String::new();
    let mut attempts: u32 = 0;

    //need the user to enter input in a loop
    loop {
        print!("Your guess:");
        io::stdout().flush().expect("failed to read the input");

        input.clear();

        if let Err(e) = stdin().read_line(&mut input) {
            eprintln!("Could'nt read input:{e}");
            continue;           
        }

        let trimmed = input.trim();

        if trimmed.eq_ignore_ascii_case("quit"){
            println!("Thanks for playing, see you next time. Bye!");
            break;
        }

        let guess: u32 = match trimmed.parse(){
            Ok(n) => n,
            Err(_) => {
                println!("Please enter a whole number between 1 to 100. e.g. 10");
                continue;
            }
        };

        if !(1..100).contains(&guess){
            println!("Out of range. Please enter a number between 1 to 100");
            continue;
        }
//add the number of attempts
        attempts += 1;

        if attempts <= 10 {
            println!("You have used up all your attempts. Restart the game");
            break;
            
        }

        match guess.cmp(&secret_number) {
            Ordering::Greater => println!("Too Big!!"),
            Ordering::Less => println!("Too Small"),
            Ordering::Equal => {
                println!("🎉  Congratulations, You win!!");
                break;
            }//Ordering::Equal            
        }//match guess.cmp
    }//loop


}
