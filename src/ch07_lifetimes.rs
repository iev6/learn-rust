// ============================================================
// Chapter 07 — Lifetimes & References
// ============================================================

// ── SECTION 1: The problem lifetimes solve ──────────────────
//
// A lifetime is a named region of code during which a reference
// is guaranteed to be valid.
//
// The borrow checker already tracks this — lifetimes are how you
// COMMUNICATE those regions to the compiler when it can't infer them.
//
// The problem lifetimes prevent — dangling references:
//
//   fn dangle() -> &String {
//       let s = String::from("hello");  // s is allocated here
//       &s                              // return a reference to s
//   }                                  // s is DROPPED here — reference dangles
//
// This is the #1 source of CVEs in C/C++. Rust refuses to compile it.
// The error: "s does not live long enough" — lifetime too short.

// ── SECTION 2: Lifetime elision ─────────────────────────────
//
// You've been writing functions with references all course.
// Where were the lifetime annotations?
//
// The compiler applies three ELISION RULES automatically:
//
//   Rule 1: each reference parameter gets its own lifetime
//     fn foo(x: &str, y: &str)  →  fn foo<'a,'b>(x: &'a str, y: &'b str)
//
//   Rule 2: if there's exactly ONE input reference, the output gets that lifetime
//     fn foo(x: &str) -> &str  →  fn foo<'a>(x: &'a str) -> &'a str
//
//   Rule 3: if one param is &self or &mut self, output gets self's lifetime
//     fn summarize(&self) -> &str  →  'a tied to self
//
// When elision rules are enough → no annotation needed.
// When they're NOT enough (ambiguous) → compiler asks you to annotate.

fn first_word(s: &str) -> &str {
    // elision rule 2 applies: one input &str → output borrows from it
    // compiler infers: fn first_word<'a>(s: &'a str) -> &'a str
    // no annotation needed
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

// ── SECTION 3: When you MUST annotate ───────────────────────
//
// When a function takes MULTIPLE references and returns a reference,
// the compiler can't tell which input the output borrows from.
//
// Example — which input does the return value come from?
//
//   fn longer(x: &str, y: &str) -> &str { ... }
//              ^             ^      ^
//              lifetime a?   b?     which one?
//
// Without annotation, the compiler refuses: ambiguous.
// You annotate to say: "the output lives as long as BOTH inputs".

fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    // 'a means: both x and y must be valid for at least 'a,
    // and the returned reference is also valid for at most 'a.
    //
    // In practice: the return value's lifetime = the SHORTER of x and y.
    // 'a constrains — it does NOT extend either lifetime.
    if x.len() >= y.len() { x } else { y }
}

fn lifetime_annotation_demo() {
    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("xy");
        result = longer(s1.as_str(), s2.as_str());
        println!("longer: {}", result); // ok — result used inside s2's scope
    }
    // println!("{}", result);  // ERROR if uncommented — s2 dropped, result dangles
}

// ── SECTION 4: Lifetimes in structs ─────────────────────────
//
// If a struct holds a REFERENCE (not an owned value), it needs a
// lifetime annotation. This says: "the struct cannot outlive
// the data its reference points to."
//
// Most of the time you'll store owned values (String, Vec, etc.)
// and avoid this entirely. But it's important to understand.

struct Excerpt<'a> {
    text: &'a str, // borrows from somewhere — must not outlive that somewhere
}

impl<'a> Excerpt<'a> {
    // elision rule 3: &self → output lifetime tied to self
    fn announce(&self, announcement: &str) -> &str {
        println!("Attention: {}", announcement);
        self.text // returns reference with lifetime of self — elision handles it
    }
}

fn struct_lifetime_demo() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence;
    {
        let i = novel.find('.').unwrap_or(novel.len());
        first_sentence = &novel[..i];
    }
    // first_sentence borrows from novel, which is still alive
    let excerpt = Excerpt {
        text: first_sentence,
    };
    println!("excerpt: {}", excerpt.announce("new book incoming"));
}

// ── SECTION 5: 'static ──────────────────────────────────────
//
// 'static is the longest possible lifetime — valid for the entire
// program. Two common sources:
//
//   1. String literals — stored in the binary, always valid
//   2. Values leaked or stored in static memory

fn static_demo() {
    // string literals are &'static str — baked into the binary
    let s: &'static str = "I live forever";
    println!("{}", s);

    // 'static appears in error messages when a closure/thread
    // needs to own its data indefinitely:
    //   thread::spawn requires F: 'static
    //   meaning the closure can't borrow from the current stack frame
}

// ── SECTION 6: Your turn — longest_word ─────────────────────
//
// Given a sentence, find the longest word and return a &str slice
// into the original sentence (no allocation).
//
// The function signature needs a lifetime annotation — the returned
// &str borrows from `sentence`, so they share a lifetime.
//
// Trade-off to think about:
//   - Return type is &str (borrow from input) — zero allocation, but
//     the caller can only use the result while `sentence` is alive.
//   - Alternative: return String (owned) — allocates, but decoupled.
//   For competitive programming, &str is almost always the right call.
//
// Hint: sentence.split_whitespace() gives you word &strs.
// Use .max_by_key(|w| w.len()) to find the longest.
// max_by_key returns Option<&&str> — you'll need .copied() or .unwrap_or("").

fn longest_word<'a>(sentence: &'a str) -> &'a str {
    // TODO: find and return the longest word as a &str slice
    // ~1-2 lines using split_whitespace + max_by_key
    //  todo!()
    sentence
        .split_whitespace()
        .max_by_key(|w| w.len())
        .unwrap_or("")
}

pub fn run_chapter_07() {
    println!("\n═══ First Word (elision) ═══");
    let sentence = String::from("hello world foo");
    println!("{}", first_word(&sentence)); // "hello"

    println!("\n═══ Longer (explicit lifetime) ═══");
    lifetime_annotation_demo();

    println!("\n═══ Struct Lifetime ═══");
    struct_lifetime_demo();

    println!("\n═══ Static ═══");
    static_demo();

    println!("\n═══ Longest Word ═══");
    let cases = vec![
        "the quick brown fox",
        "rust lifetimes are not scary",
        "hi",
        "",
    ];
    for s in cases {
        println!("  {:?} → {:?}", s, longest_word(s));
    }
}
