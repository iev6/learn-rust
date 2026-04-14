// ============================================================
// Chapter 04 — Collections: Vec, HashMap, BTreeMap
// ============================================================

use std::collections::{HashMap, BTreeMap};

// ── SECTION 1: Vec ──────────────────────────────────────────
//
// Vec<T> is a heap-allocated, growable array.
// C++ analogy: std::vector<T>
// Python analogy: list
//
// Internally: (ptr, len, capacity) — same layout as C++ vector.

fn vec_basics() {
    // Three ways to create a Vec
    let mut v1: Vec<i32> = Vec::new();          // empty, untyped until first push
    let mut v2 = Vec::with_capacity(10);        // pre-allocates heap — no reallocs for 10 items
    let     v3 = vec![1, 2, 3, 4, 5];          // macro shorthand, like Python [1,2,3,4,5]

    v1.push(42);
    v2.push(99u32);   // type inferred from first push

    // SAFE vs UNSAFE access — this is Rust's core safety story for indexing
    let x = v3[2];           // panics if out of bounds — like C++ without bounds checking
    let y = v3.get(2);       // returns Option<&i32> — like Python's .get() on a dict
    let z = v3.get(99);      // None — no panic

    println!("v3[2]         = {}", x);
    println!("v3.get(2)     = {:?}", y);   // Some(3)
    println!("v3.get(99)    = {:?}", z);   // None

    // Slices — borrow a contiguous range (zero-copy view, like C++ span)
    let middle: &[i32] = &v3[1..4];   // borrows indices 1,2,3 as a slice
    println!("middle slice  = {:?}", middle);

    // Mutation patterns
    let mut scores = vec![5, 3, 8, 1, 9, 2];
    scores.sort();                   // in-place, like C++ std::sort
    scores.dedup();                  // removes consecutive duplicates (only useful post-sort)
    scores.retain(|&x| x > 3);      // keep only elements > 3 (like Python's filter)
    println!("filtered sort = {:?}", scores);

    // pop() returns Option<T> — None if empty
    while let Some(val) = scores.pop() {
        print!("{} ", val);
    }
    println!();

    // Ownership note: v1, v2 are mut, but v3 is not — you can't push to v3
    // `middle` borrows from `v3`, so it must be dropped BEFORE v3 is moved.
    // The borrow checker enforces this — in C++ this would be silent UB.
    let _ = middle;  // ends the borrow — drop() doesn't work on references, only owned values
    let _ = (v1, v2, v3);
}

// ── SECTION 2: HashMap ──────────────────────────────────────
//
// HashMap<K, V>: O(1) amortized lookup, no ordering guarantee.
// C++: std::unordered_map<K, V>
// Python: dict
//
// KEY CONSTRAINT: K must implement Hash + Eq.
// Primitives, String, &str all satisfy this automatically.

fn hashmap_basics() {
    let mut scores: HashMap<String, u32> = HashMap::new();

    // Insert — takes ownership of the key (String here)
    scores.insert("Alice".to_string(), 95);
    scores.insert("Bob".to_string(),   87);
    scores.insert("Carol".to_string(), 92);

    // get() returns Option<&V> — borrows, doesn't move
    if let Some(score) = scores.get("Alice") {
        println!("Alice's score: {}", score);
    }

    // contains_key
    println!("Has Dave? {}", scores.contains_key("Dave"));

    // Iterating — order is NOT guaranteed (unlike Python 3.7+ insertion order)
    for (name, score) in &scores {
        println!("  {} → {}", name, score);
    }

    // Overwrite vs. skip-if-exists — TWO different patterns:
    scores.insert("Alice".to_string(), 100);        // OVERWRITES — always
    scores.entry("Dave".to_string()).or_insert(80); // INSERT ONLY IF MISSING — skips Alice/Bob/Carol

    println!("Alice after overwrite: {:?}", scores.get("Alice")); // 100
    println!("Dave (new):            {:?}", scores.get("Dave"));  // 80
}

// ── SECTION 3: Entry API — THE key competitive programming pattern ──────────
//
// The Entry API avoids a double hash lookup.
//
// Naive (BAD — two lookups):
//   if !map.contains_key(k) { map.insert(k, 0); }
//   *map.get_mut(k).unwrap() += 1;
//
// Entry API (GOOD — one lookup):
//   *map.entry(k).or_insert(0) += 1;
//
// This is the standard frequency counter pattern in Rust.

fn frequency_counter(words: &[&str]) -> HashMap<String, usize> {
    let mut freq: HashMap<String, usize> = HashMap::new();

    for &word in words {
        // TODO: use the entry API to count word frequencies
        // entry(key) returns an Entry — a handle to the slot in the map
        //   .or_insert(0)  — inserts 0 if the key is new, returns &mut usize either way
        //   then += 1 increments whatever value is there
        //
        // Your turn: write the one-liner that builds the frequency map.
        // This is ~5-10 lines if you want to also lowercase and strip punctuation.
        *freq.entry(word.to_string()).or_insert(0) += 1;
        //let _ = word; // remove this line when you implement it
    }

    freq
}

// ── SECTION 4: BTreeMap ─────────────────────────────────────
//
// BTreeMap<K, V>: O(log n), SORTED by key order.
// C++: std::map<K, V>
// Python: no builtin (use sortedcontainers.SortedDict)
//
// USE BTreeMap when you need:
//   - Sorted iteration (e.g., print scores in order)
//   - Range queries (e.g., all keys from 10 to 50)
//   - Min/max key access (.keys().next(), .keys().rev().next())

fn btreemap_demo() {
    let mut leaderboard: BTreeMap<u32, String> = BTreeMap::new();

    leaderboard.insert(92, "Carol".to_string());
    leaderboard.insert(87, "Bob".to_string());
    leaderboard.insert(95, "Alice".to_string());
    leaderboard.insert(70, "Dave".to_string());

    // Iteration is ALWAYS in ascending key order — unlike HashMap
    println!("Leaderboard (ascending score):");
    for (score, name) in &leaderboard {
        println!("  {:3} — {}", score, name);
    }

    // Reverse — descending (typical leaderboard display)
    println!("Leaderboard (top down):");
    for (score, name) in leaderboard.iter().rev() {
        println!("  {:3} — {}", score, name);
    }

    // RANGE QUERIES — no equivalent in HashMap, unique to BTreeMap
    // Find all players scoring between 85 and 95 (inclusive)
    println!("Players scoring 85–95:");
    for (score, name) in leaderboard.range(85..=95) {
        println!("  {:3} — {}", score, name);
    }

    // Min and max key
    let min_score = leaderboard.keys().next();
    let max_score = leaderboard.keys().rev().next();
    println!("Lowest score:  {:?}", min_score);
    println!("Highest score: {:?}", max_score);
}

pub fn run_chapter_04() {
    println!("\n═══ Vec Basics ═══");
    vec_basics();

    println!("\n═══ HashMap Basics ═══");
    hashmap_basics();

    println!("\n═══ Frequency Counter ═══");
    let words = vec!["the", "quick", "brown", "fox", "the", "fox", "jumped", "the"];
    let freq = frequency_counter(&words);
    // sorted output using BTreeMap trick
    let sorted: BTreeMap<_, _> = freq.iter().collect();
    for (word, count) in sorted {
        println!("  {:10} → {}", word, count);
    }

    println!("\n═══ BTreeMap Demo ═══");
    btreemap_demo();
}
