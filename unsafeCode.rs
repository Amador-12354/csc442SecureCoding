// UNSAFE VERSION: the same viewer, with a deliberate memory bug.

// `io` lets us read the keyboard and write to the screen.
// `Write` gives us `flush()`.
use std::io::{self, Write};

// The program starts running here.
fn main() {
    // A fixed-size array of five unsigned whole numbers.
    let scores: [u32; 5] = [980, 870, 760, 650, 540];

    // A raw pointer to the first score. It does not know the array's length.
    let first_score: *const u32 = scores.as_ptr();

    // Print a welcome banner once.
    println!("==============================");
    println!("      HIGH SCORE VIEWER       ");
    println!("==============================");

    // Keep asking until the user quits.
    loop {
        // Tell the user what they should type.
        print!("\nPick a position from 0 to 4 (or q to quit): ");

        // Show the prompt right away.
        io::stdout().flush().expect("Could not show the prompt");

        // An empty String to hold what the user types
        let mut input = String::new();

        // Vulnerability here is that input length is not limited
        let bytes = io::stdin()
            .read_line(&mut input)
            .expect("Could not read input");

        // Zero bytes means the input was closed
        if bytes == 0 {
            break;
        }

        // Remove spaces and the newline
        let choice = input.trim();

        // Let the user quit with q or Q.
        if choice.eq_ignore_ascii_case("q") {
            break;
        }

        // Try to turn the text into a position number.
        match choice.parse::<usize>() {
            // Any non-negative number is accepted here.
            Ok(position) => {
                // Serious vulnerability here is that there are no bounds check
                // So a position of 5 or more reads outside the array.
                // This is "undefined behavior": it might show junk,
                // leak other data, crash, or appear to work.
                // The fix would be to check `position < scores.len()` first.
                let score = unsafe { *first_score.add(position) };

                // Show whatever was read.
                println!("Position {} has {} points!", position, score);
            }
            // Text that is not a number is rejected.
            Err(_) => println!("Oops! Please type a number or q."),
        }
    }

    // Says goodbye
    println!("\nThanks for playing. Goodbye!");
}