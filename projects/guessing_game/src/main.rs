use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn gen_secret(up: u32) -> u32 {
    rand::thread_rng().gen_range(1..=up)
}


fn main() {
    println!("Guess the number!");

    let secret = gen_secret(100);

    'game_loop: loop {
        println!("Input your guess:");
        let mut guess = String::new();
    
        io::stdin()
            .read_line(&mut guess)
            .expect("Fail to read a line");
    
        let guess: u32 = match guess.trim().parse() {//.expect("Please enter a number");
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a number");
                continue;
            }
        };

        println!("Your guess: {guess}");
    
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!!!");
                break 'game_loop;
            }
        }    
    }
}
