// ============================================================
// Chapter 05 — Iterators & Closures
// ============================================================

use std::collections::HashMap;

// ── SECTION 1: The three iterator methods ───────────────────
//
// The single most important thing to learn about iterators:
// which one you call determines what happens to ownership.
//
//   v.iter()       → yields &T       — borrows v, v still usable after
//   v.iter_mut()   → yields &mut T   — mutably borrows v
//   v.into_iter()  → yields T        — MOVES v, v is gone after
//
// Python analogy: all three look like `for x in collection` — Rust
// makes the ownership intent explicit in the method name.
//
// C++ analogy:
//   iter()       ≈ begin()/end() on a const ref
//   iter_mut()   ≈ begin()/end() on a non-const ref
//   into_iter()  ≈ std::make_move_iterator(begin()) — consuming move

fn iter_ownership() {
    let words = vec!["alpha", "beta", "gamma", "delta"];

    // iter() — borrows. We can still use `words` after.
    for w in words.iter() {
        print!("{} ", w);   // w is &&str — auto-deref makes it feel like &str
    }
    println!();
    println!("still own words: {:?}", words);  // ← works, iter() didn't consume

    // into_iter() on a Vec<T> — MOVES each element out.
    let numbers = vec![1u32, 2, 3, 4, 5];
    for n in numbers.into_iter() {
        print!("{} ", n);   // n is u32, moved out of the Vec
    }
    println!();
    // println!("{:?}", numbers);  // ← COMPILE ERROR: numbers moved into iterator

    // iter_mut() — modify in place
    let mut scores = vec![10, 20, 30, 40];
    for s in scores.iter_mut() {
        *s *= 2;   // s is &mut i32 — must deref to assign
    }
    println!("doubled: {:?}", scores);  // [20, 40, 60, 80]
}

// ── SECTION 2: Closures ─────────────────────────────────────
//
// Closures are anonymous functions that can CAPTURE variables from
// their surrounding scope.
//
// Syntax: |params| expression         (single expression, no braces)
//         |params| { statements }     (block body)
//
// Three closure traits — the compiler picks the tightest one:
//   FnOnce  — can be called once; captures by MOVE (consumes captured vars)
//   FnMut   — can be called many times; captures by &mut
//   Fn      — can be called many times; captures by & (read-only)
//
// You almost never need to write these bounds yourself — the compiler
// infers them. But you'll see them in error messages.

fn closures_intro() {
    let base = 10;

    // Captures `base` by reference (Fn) — reads it, doesn't consume
    let add_base = |x| x + base;
    println!("5 + base = {}", add_base(5));
    println!("base still: {}", base);   // ← still accessible, borrowed not moved

    // Mutable capture (FnMut) — closure modifies a captured variable
    let mut count = 0;
    let mut increment = || { count += 1; count };
    println!("count: {}", increment());  // 1
    println!("count: {}", increment());  // 2
    println!("count: {}", increment());  // 3
    // Note: can't use `count` here while `increment` holds a &mut borrow
    drop(increment);
    println!("final count: {}", count);  // 3 — borrow released

    // Move closure — takes ownership of captured vars (FnOnce if consumed)
    let name = String::from("Giri");
    let greet = move || println!("Hello, {}!", name);  // name MOVED into closure
    greet();
    greet();  // still works — FnOnce only if the closure itself consumes `name`
    // println!("{}", name);  // ← COMPILE ERROR: name moved into closure
}

// ── SECTION 3: Lazy adapter chain ───────────────────────────
//
// Iterator adapters return a NEW iterator — they don't run yet.
// Nothing happens until a CONSUMER pulls values.
//
// Common adapters (lazy):
//   .map(|x| ...)        transform each element
//   .filter(|x| ...)     keep elements where predicate is true
//   .enumerate()         yields (index, value) pairs
//   .zip(other)          pairs up two iterators
//   .take(n)             stop after n elements
//   .skip(n)             skip first n elements
//   .flat_map(|x| ...)   map then flatten one level
//   .chain(other)        append another iterator
//   .peekable()          lets you peek at next without consuming
//
// Common consumers (trigger execution):
//   .collect::<Vec<_>>() materialise into a collection
//   .sum() / .product()  fold into a number
//   .count()             how many elements
//   .any(|x| ...) / .all(|x| ...)
//   .max() / .min()      return Option<T>
//   .fold(init, |acc, x| ...) generalised reduce
//   .for_each(|x| ...)   like a for loop but as a method

fn lazy_chains() {
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Chain: square evens, collect to Vec
    let even_squares: Vec<i32> = nums.iter()
        .filter(|&&x| x % 2 == 0)   // &&x because iter() yields &i32, filter passes &&i32
        .map(|&x| x * x)
        .collect();
    println!("even squares:  {:?}", even_squares);  // [4, 16, 36, 64, 100]

    // sum — consumer that folds with +
    let total: i32 = nums.iter().sum();
    println!("sum 1..=10:    {}", total);   // 55

    // enumerate + map — attach indices
    let indexed: Vec<String> = nums.iter()
        .take(3)
        .enumerate()
        .map(|(i, val)| format!("[{}]={}", i, val))
        .collect();
    println!("indexed:       {:?}", indexed);

    // zip — pair two slices together
    let keys   = vec!["a", "b", "c"];
    let values = vec![1u32, 2, 3];
    let map: HashMap<&str, u32> = keys.iter()
        .copied()          // &&str → &str (copied() is map(|x| *x) for Copy types)
        .zip(values.iter().copied())
        .collect();
    println!("zipped map:    {:?}", map);

    // fold — generalised reduce; here we build a running product
    let product: i32 = nums.iter().take(5).fold(1, |acc, &x| acc * x);
    println!("5! =           {}", product);  // 120

    // any / all — short-circuit
    let has_even = nums.iter().any(|&x| x % 2 == 0);
    let all_pos  = nums.iter().all(|&x| x > 0);
    println!("has even:      {}", has_even);
    println!("all positive:  {}", all_pos);
}

// ── SECTION 4: Your turn — process a leaderboard ────────────
//
// Given a list of (name, score) pairs, return the names of the top-3
// players, sorted highest-first, as a Vec<String>.
//
// Concepts to use:
//   - sort_by() or sort_by_key() on a Vec (sorts in place)
//   - .iter() + .map() + .take() + .collect()
//   - Or try: sort, then slice, then map names out
//
// Trade-off to consider:
//   Option A: sort the Vec in place, then take first 3 with .iter().take(3)
//   Option B: use a BTreeMap (insert score→name) then .rev().take(3)
//   Option B has a bug — what is it? (hint: duplicate scores)
//
// Your implementation goes here. ~5-8 lines.

fn top_n(entries: &mut Vec<(&str, u32)>, n: usize) -> Vec<String> {
    // TODO: sort `entries` by score descending, return top n names
    // Hint: entries.sort_by(|a, b| b.1.cmp(&a.1))  ← sort by second field, reversed
    // Then: .iter().take(n).map(|(name, _)| name.to_string()).collect()
    // vec![] // replace this
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    entries.iter().take(n).map(|(name, _)| name.to_string()).collect()
}

pub fn run_chapter_05() {
    println!("\n═══ Iterator Ownership ═══");
    iter_ownership();

    println!("\n═══ Closures ═══");
    closures_intro();

    println!("\n═══ Lazy Chains ═══");
    lazy_chains();

    println!("\n═══ Top-N Leaderboard ═══");
    let mut entries = vec![
        ("Alice", 95u32),
        ("Bob",   87),
        ("Carol", 92),
        ("Dave",  70),
        ("Eve",   98),
        ("Frank", 88),
    ];
    let top3 = top_n(&mut entries, 3);
    println!("top 3: {:?}", top3);   // ["Eve", "Alice", "Carol"]
}
