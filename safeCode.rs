// SAFE VERSION: a high score viewer that uses only safe Rust.

// `io` lets us read the keyboard and write to the screen.
// `Write` gives us `flush()`.
use std::io::{self, Write};

// The program starts running here.
fn main() {
    // A fixed-size array of five unsigned (never negative) whole numbers.
    let scores: [u32; 5] = [980, 870, 760, 650, 540];

    // Prints welcome banner 
    println!("==============================");
    println!("       HIGH SCORE VIEWER      ");
    println!("==============================");
    // Keep asking until the user quits.
    loop {
        // Tell the user exactly what they can type.
        print!("\nPick a rank from 1 to 5 (or q to quit): ");

        // Show the prompt right away, before waiting for input.
        io::stdout().flush().expect("Could not show the prompt");

        // An empty, changeable String to hold what the user types.
        let mut input = String::new();

        // Only vulnerability is that there is no limit on input length,
        // so a huge line of text would use a lot of memory
        let bytes = io::stdin()
            .read_line(&mut input)
            .expect("Could not read input");

        // Zero bytes means the input was closed, so stops looping.
        if bytes == 0 {
            break;
        }

        // Remove spaces and the Enter key's newline.
        let choice = input.trim();

        // Let the user quit with q or Q.
        if choice.eq_ignore_ascii_case("q") {
            break;
        }

        // Tries to turn the text into a number.
        match choice.parse::<usize>() {
            // It is a number, and it is in the range 1 to 5.
            Ok(rank) if (1..=scores.len()).contains(&rank) => {
                // Arrays start at 0, so rank 1 is at position 0.
                // Safe Rust also checks this position for us.
                println!("Rank {} has {} points!", rank, scores[rank - 1]);
            }
            // Anything else gets a friendly message.
            _ => println!("Oops! Please type 1, 2, 3, 4, 5, or q."),
        }
    }

    // Say goodbye after the loop ends.
    println!("\nThanks for playing. Goodbye!");
}