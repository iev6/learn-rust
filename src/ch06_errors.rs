// ============================================================
// Chapter 06 — Error Handling: Result, Option, ?
// ============================================================

use std::num::ParseIntError;

// ── SECTION 1: Option<T> ────────────────────────────────────
//
// Option<T> represents a value that may or may not exist.
// It replaces null/None/undefined — there is NO null in Rust.
//
// C++ analogy: std::optional<T>   (C++17)
// Python analogy: returning None, or using Optional[T] hints
//
// Two variants:
//   Some(value)  — contains a value
//   None         — contains nothing

fn option_basics() {
    let scores = vec![10u32, 40, 20, 30];

    // Vec::get() returns Option<&T> — already seen in ch04
    let first = scores.get(0);   // Some(&10)
    let oob   = scores.get(99);  // None

    // Pattern match — the explicit way
    match first {
        Some(v) => println!("first: {}", v),
        None    => println!("no first element"),
    }

    // if let — when you only care about Some
    if let Some(v) = scores.get(1) {
        println!("second: {}", v);
    }

    // ── Option combinators ──────────────────────────────────
    // These let you transform/chain Options without match boilerplate.

    // .copied() — converts Option<&T> to Option<T> for Copy types
    // scores.get() returns Option<&u32>; we want Option<u32> to do math
    let first = first.copied();   // Option<u32>
    let oob   = oob.copied();     // Option<u32>

    // .map() — transform the inner value if Some, pass None through
    let doubled = first.map(|v| v * 2);   // Some(20)
    let nothing = oob.map(|v| v * 2);     // None — map is a no-op on None

    // .unwrap_or(default) — extract value or use a fallback
    println!("first doubled:  {}", doubled.unwrap_or(0));   // 20
    println!("oob doubled:    {}", nothing.unwrap_or(0));   // 0

    // .unwrap_or_else(|| ...) — lazy default, only evaluated if None
    let val = oob.unwrap_or_else(|| scores.len() as u32 * 10);
    println!("lazy fallback:  {}", val);   // 40 (len=4, *10)

    // .and_then() — chain Options, flat-map style
    // if Some, apply fn that returns Option; if None, pass None through
    // same as .map() but the closure returns Option not T
    let result = scores.get(0).copied()
        .and_then(|v| if v > 5 { Some(v * 100) } else { None });
    println!("and_then:       {:?}", result);  // Some(1000)

    // .unwrap() — panics if None. Use only when you're CERTAIN it's Some.
    // .expect("msg") — same but with a custom panic message (better for debugging)
    let definitely = scores.get(0).expect("scores must have at least one element");
    println!("expect:         {}", definitely);
}

// ── SECTION 2: Result<T, E> ─────────────────────────────────
//
// Result<T, E> represents an operation that can succeed or fail.
// It's an enum with two variants:
//   Ok(value)  — success, contains the result
//   Err(error) — failure, contains the error
//
// C++23 analogy: std::expected<T, E>
// Python analogy: try/except — but errors are values, not exceptions
//
// KEY difference from Python exceptions:
//   Python: errors throw implicitly, propagate automatically, can be ignored
//   Rust: errors are values, must be explicitly handled or propagated

fn result_basics() {
    // parse() returns Result<T, ParseIntError>
    let good: Result<i32, _> = "42".parse();
    let bad:  Result<i32, _> = "abc".parse();

    println!("good parse: {:?}", good);   // Ok(42)
    println!("bad parse:  {:?}", bad);    // Err(ParseIntError { ... })

    // .is_ok() / .is_err() — quick boolean check (borrows, doesn't move)
    println!("good is_ok: {}", good.is_ok());   // true
    println!("bad is_err: {}", bad.is_err());   // true

    // match — consumes good, so do this after the borrows above
    match good {
        Ok(n)  => println!("parsed: {}", n),
        Err(e) => println!("error:  {}", e),
    }
    // `good` is moved — use fresh bindings for the rest

    // .map() — transform Ok value, pass Err through
    let good2: Result<i32, _> = "42".parse();
    let bad2:  Result<i32, _> = "abc".parse();
    let doubled  = good2.map(|n| n * 2);                          // Ok(84)
    let still_err = bad2.map_err(|e| format!("failed: {}", e));  // Err("failed: ...")
    println!("doubled:    {:?}", doubled);
    println!("mapped err: {:?}", still_err);

    // .unwrap_or(default) — extract or fallback
    let good3: Result<i32, _> = "42".parse();
    let bad3:  Result<i32, _> = "abc".parse();
    println!("good or 0:  {}", good3.unwrap_or(0));   // 42
    println!("bad or 0:   {}", bad3.unwrap_or(0));    // 0

    // .ok() — convert Result<T,E> to Option<T>, discards the error
    let good4: Result<i32, _> = "42".parse();
    let bad4:  Result<i32, _> = "abc".parse();
    let opt: Option<i32> = good4.ok();   // Some(42)
    let none: Option<i32> = bad4.ok();   // None
    println!("ok():       {:?} {:?}", opt, none);
}

// ── SECTION 3: The ? operator ───────────────────────────────
//
// ? is syntactic sugar for "if Err/None, return it immediately".
//
// What it expands to:
//
//   let x = some_result?;
//
// is equivalent to:
//
//   let x = match some_result {
//       Ok(val)  => val,
//       Err(e)   => return Err(e.into()),  // .into() converts error types
//   };
//
// REQUIREMENT: the function using ? must return Result or Option.
//
// Python analogy: raise — but you opt in per call-site, not per function.
// C++ analogy: throw — but the function signature tells you it can fail.

// A function that parses a string into a positive i32.
// Returns Result so it can use ? internally.
fn parse_positive(s: &str) -> Result<u32, String> {
    let n: i32 = s.trim().parse()
        .map_err(|_| format!("'{}' is not a number", s))?;
    //                                                   ^
    //  ? here: if parse() returned Err, convert it to String and RETURN early

    if n < 0 {
        return Err(format!("'{}' is negative", s));
    }

    Ok(n as u32)
}

// Chaining ? through multiple fallible steps — reads like synchronous code
fn sum_of_two(a: &str, b: &str) -> Result<u32, String> {
    let x = parse_positive(a)?;  // early return if a fails
    let y = parse_positive(b)?;  // early return if b fails
    Ok(x + y)
}

fn question_mark_demo() {
    println!("{:?}", sum_of_two("10", "20"));      // Ok(30)
    println!("{:?}", sum_of_two("10", "abc"));     // Err("'abc' is not a number")
    println!("{:?}", sum_of_two("10", "-5"));      // Err("'-5' is negative")
}

// ── SECTION 4: Your turn — competitive programming input parser ─
//
// In competitive programming, input is typically a line of
// space-separated integers. Parsing it safely is the #1 use case
// for ? in real Rust CP code.
//
// Implement: parse a &str line like "3 1 4 1 5 9" into Vec<i32>.
// Return Err if ANY token fails to parse.
//
// Hint — the chain:
//   s.split_whitespace()          → iterator of &str tokens
//   .map(|t| t.parse::<i32>())    → iterator of Result<i32, ParseIntError>
//   .collect::<Result<Vec<i32>, _>>()  → one Result containing the whole Vec
//                                        short-circuits on first Err
//
// That last collect() trick is the key insight:
//   collect() into Result<Vec<T>, E> — if ANY element is Err, the whole
//   collect is Err. If all are Ok, you get Ok(Vec<T>).
//   This is different from collect() into Vec<Result<T,E>>.
//
// Then use ? at the call-site to propagate.

fn parse_line(s: &str) -> Result<Vec<i32>, ParseIntError> {
    // TODO: implement using split_whitespace + map + collect
    // ~1-2 lines
    // todo!()
    s.split_whitespace().map(|t| t.parse::<i32>()).collect::<Result<Vec<i32>, _>>()
}

pub fn run_chapter_06() {
    println!("\n═══ Option Basics ═══");
    option_basics();

    println!("\n═══ Result Basics ═══");
    result_basics();

    println!("\n═══ ? Operator ═══");
    question_mark_demo();

    println!("\n═══ Input Parser ═══");
    let cases = vec![
        "3 1 4 1 5 9",
        "10 20 30",
        "1 two 3",     // should fail
        "",
    ];
    for case in cases {
        match parse_line(case) {
            Ok(nums)  => println!("  {:?} → {:?}", case, nums),
            Err(e)    => println!("  {:?} → Err({})", case, e),
        }
    }
}
