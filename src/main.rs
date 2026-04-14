mod ch04_collections;
mod ch05_iterators;
mod ch06_errors;
mod ch07_lifetimes;
mod ch08_smart_pointers;

use std::io;
use std::fmt;   // fmt contains the Display and Debug traits
use rand::Rng;

// --- TRAIT DEFINITION ---
// A trait declares method signatures. Any type that `impl`s it must provide them.
trait Summary {
    fn summarize(&self) -> String;

    // Traits can have DEFAULT implementations — types can override or inherit them.
    fn label(&self) -> String {
        format!("[ {} ]", self.summarize())  // calls the required method
    }
}

// #[derive] auto-generates trait implementations.
// Debug  → enables {:?} and {:#?} formatting
// Clone  → enables .clone() to make a deep copy
// PartialEq → enables == and != comparisons between values
#[derive(Debug, Clone, PartialEq)]
enum GuessResult {
    TooLow,
    TooHigh,
    Correct(u32),
    GameOver(u32),
}

#[derive(Debug)]
struct Game {
    secret:       u32,
    attempts:     u32,
    max_attempts: u32,
    last_guess:   Option<u32>,
}

// --- IMPLEMENT A TRAIT FOR A TYPE ---
// Same `impl` keyword, but written as `impl TraitName for TypeName`
impl Summary for Game {
    fn summarize(&self) -> String {
        format!(
            "{}/{} attempts, last guess: {}",
            self.attempts,
            self.max_attempts,
            self.last_guess.map_or("none".to_string(), |n| n.to_string())
            //              ^^^^^^^ Option method: returns default if None, applies fn if Some
        )
    }
    // `label()` not implemented here — falls back to the default in the trait
}

// --- STANDARD LIBRARY TRAIT: Display ---
// Implementing Display lets you use {} in println! for your type.
// It's just a trait with one required method: fmt()
impl fmt::Display for GuessResult {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let msg = match self {
            GuessResult::TooLow           => "Too low!".to_string(),
            GuessResult::TooHigh          => "Too high!".to_string(),
            GuessResult::Correct(n)       => format!("Correct in {} attempt(s)!", n),
            GuessResult::GameOver(secret) => format!("Game over. Answer: {}", secret),
        };
        write!(f, "{}", msg)  // write! into the formatter — like a targeted println!
    }
}

// --- GENERIC FUNCTION with TRAIT BOUNDS ---
// T can be any type, but ONLY if it implements PartialOrd and fmt::Display.
// Without the bounds, we couldn't use < or println! on T.
//
// Two equivalent syntaxes:
//   fn largest<T: PartialOrd>(list: &[T]) -> &T       ← inline bounds
//   fn largest<T>(list: &[T]) -> &T where T: PartialOrd  ← where clause (cleaner for many bounds)
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut biggest = &list[0];
    for item in list {
        if item > biggest {   // only works because T: PartialOrd
            biggest = item;
        }
    }
    biggest  // return a reference to the largest element
}

// `impl Trait` syntax — alternative to generic + bound for simple cases.
// "accepts any type that implements Summary" without naming a type parameter.
fn print_summary(item: &impl Summary) {
    println!("Summary: {}", item.summarize());
    println!("Label:   {}", item.label());    // uses the default impl
}

impl Game {
    fn new(max_attempts: u32) -> Self {
        Self {
            secret: rand::thread_rng().gen_range(1..=100),
            attempts: 0,
            max_attempts,
            last_guess: None,
        }
    }

    fn guess(&mut self, n: u32) -> GuessResult {
        self.attempts += 1;
        self.last_guess = Some(n);

        if self.attempts >= self.max_attempts && n != self.secret {
            return GuessResult::GameOver(self.secret);
        }

        match n.cmp(&self.secret) {
            std::cmp::Ordering::Less    => GuessResult::TooLow,
            std::cmp::Ordering::Greater => GuessResult::TooHigh,
            std::cmp::Ordering::Equal   => GuessResult::Correct(self.attempts),
        }
    }
}

fn main() {
    ch08_smart_pointers::run_chapter_08();
    return; // comment out this line to play the guessing game instead

    let mut game = Game::new(7);
    println!("Guess a number (1–100). {} attempts.", game.max_attempts);

    // {:#?} pretty-prints the struct — only possible because we derived Debug
    println!("Initial state: {:#?}", game);

    // Generic function — same code, works on u32 and char (both PartialOrd)
    let scores = vec![34u32, 78, 12, 91, 55];
    println!("Highest score: {}", largest(&scores));

    let chars = vec!['z', 'a', 'm', 'b'];
    println!("Last char alphabetically: {}", largest(&chars));

    // impl Trait — Game implements Summary, so this works
    print_summary(&game);

    loop {
        if let Some(last) = game.last_guess {
            // game.summarize() works because Game implements Summary
            println!("Status: {}", game.summarize());
            let _ = last; // suppress unused warning
        }

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("read error");

        let n: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_)  => { println!("Numbers only."); continue; }
        };

        let result = game.guess(n);

        // GuessResult implements Display, so we can use {} directly
        println!("{}", result);

        match result {
            GuessResult::Correct(_) | GuessResult::GameOver(_) => break,
            _ => {}
        }
    }
}
