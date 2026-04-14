# Rust Learnings — Q&A Log

Questions asked during lessons, with answers. Running log across sessions.

---

## Chapter 07 — Lifetimes & References

### Q: How to get the first max (not last) when there's a tie in max_by_key?

`max_by_key` keeps the **last** equal maximum encountered (scans left→right). To get the first, reverse the iterator — now the last seen in reversed order = first in original:

```rust
// last max (default)
iter.max_by_key(|w| w.len())

// first max — .rev() before max_by_key
iter.rev().max_by_key(|w| w.len())
```

For custom tiebreaks, use `max_by` with `.then()`:
```rust
iter.max_by(|a, b| {
    a.len().cmp(&b.len())   // primary
        .then(b.cmp(a))     // tiebreak: alphabetically earlier wins
})
```

---

### Q: Clippy warns "explicit lifetimes could be elided" — what does it mean?

Elision rule 2: if there's exactly ONE input reference, the output lifetime is inferred automatically — writing `'a` adds no information.

```rust
// redundant — clippy warns
fn longest_word<'a>(sentence: &'a str) -> &'a str { ... }

// equivalent — elided, what clippy wants
fn longest_word(sentence: &str) -> &str { ... }
```

`longer<'a>(x, y)` with two inputs is NOT elided — compiler can't guess which input the output borrows from. That annotation is genuinely required.

**Rule of thumb:**
```
One input ref            → elide — annotation is noise
Two+ input refs, one output ref → annotate — compiler requires it
&self method returning ref  → elide — rule 3 ties to self
```

---

### Q: How does Some(i) work in a match arm?

`Some` is not a keyword — it's an enum variant. `Some(i)` in a match arm does two things at once: checks the variant AND binds the inner value to `i`.

```rust
match s.find(' ') {
    Some(i) => &s[..i],  // confirmed it's Some, i is the usize inside
    None    => s,
}
```

The name `i` is arbitrary — `Some(pos)`, `Some(index)` all work the same.

Works the same way for any enum with data:
```rust
Ok(value)                    // extract success value from Result
Err(error)                   // extract error from Result
GuessResult::Correct(n)      // extract n from custom enum variant
```

C++ equivalent is manual: check `!= npos`, then extract separately. Rust collapses both steps into `Some(i)`.

---

### Q: How does match s.find(' ') work?

`str::find()` returns `Option<usize>` — byte index of first match, or `None`:
```rust
"hello world".find(' ')  // Some(5)
"hello".find(' ')        // None
```

Match handles both — `Some(i)` gives the index to slice at:
```rust
match s.find(' ') {
    Some(i) => &s[..i],  // "hello" — slice up to (not including) the space
    None    => s,         // whole string is one word
}
```

**Range syntax:** `&s[..i]` = start up to index i (exclusive). Same as Python's `s[:i]`.
```rust
let s = "hello world";
&s[..5]   // "hello"
&s[5..]   // " world"
&s[1..4]  // "ell"
```

**Key difference from Python:** `&s[..i]` is a zero-copy view (pointer+length into original). Python's `s[:i]` always allocates a new string. That's why the return type is `&str` not `String`.

---

## Chapter 05 — Iterators & Closures

### Q: Explain closures. How do I sort multi-dimensional vectors? How do sort_by arguments expand?

**Closures** — function literals that capture from their scope:
```rust
let tax = 0.2;
let after_tax = |price: f64| price * (1.0 - tax);  // captures `tax` by &
```
Plain `fn` can't capture — closures can. Three capture modes (compiler picks weakest):
- `&` — reads captured var (Fn) — callable many times
- `&mut` — modifies captured var (FnMut)
- `move` — takes ownership (required for threads)

**`sort_by` argument types** — `|a, b|` receives `&Element` (reference to each item):
```rust
// Vec<Vec<i32>>     → a: &Vec<i32>,    b: &Vec<i32>
// Vec<(&str, u32)>  → a: &(&str, u32), b: &(&str, u32)
```

**Multi-field sort with `.then()`** — falls through to next comparison when Equal:
```rust
players.sort_by(|a, b| {
    b.1.cmp(&a.1)            // score descending
       .then(b.2.cmp(&a.2)) // then level descending if tied
       .then(a.0.cmp(b.0))  // then name ascending if both tied
});
```

`.then_with(|| ...)` is the lazy version — secondary closure only called when first is `Equal`.

---

### Q: Explain turbofish — ::<Type> after collect() or parse()

Turbofish `::<Type>` tells the compiler which concrete type a generic function should produce when it can't infer it from context. Compiler looks for: (1) binding annotation, (2) usage context, (3) turbofish.

```rust
// These are equivalent — annotation vs turbofish
let n: i32 = "42".parse().unwrap();
let n = "42".parse::<i32>().unwrap();  // turbofish

// _ as wildcard — infer element type, specify container
let v = iter.collect::<Vec<_>>();
```

**Must use turbofish for `collect::<Result<Vec<T>,_>>()`** — two valid interpretations exist:
```rust
.collect::<Vec<Result<i32, _>>>()     // Vec of Results — keeps all errors
.collect::<Result<Vec<i32>, _>>()     // one Result — short-circuits on first Err
```
Compiler can't pick, so you must say which.

**Decision rule:**
- Prefer annotation on binding: `let v: Vec<i32> = iter.collect();`
- Use turbofish when there's no binding (returning directly, inside chains)
- Always use turbofish for `collect::<Result<Vec<_>, _>>()`

---

### Q: Why can't collect() go inside a map() closure?

`map` and `collect` operate at different levels:
```
iterator: [("Eve", 98), ("Alice", 95), ("Carol", 92)]
map:       "Eve"         "Alice"        "Carol"    ← one element at a time
collect:  ["Eve",        "Alice",       "Carol"]   ← gathers ALL of them
```
Inside the map closure you have **one element** — nothing to collect yet. `collect()` needs the whole stream. It always terminates the chain, never lives inside it.

```rust
// WRONG — collect() inside closure, acting on a single String
.map(|(name, _)| name.to_string().collect())

// CORRECT — collect() after the chain, gathers all mapped values
.map(|(name, _)| name.to_string()).collect()
```

Python analogy: you'd never write `list(map(lambda x: list(x), items))` expecting to collect the outer list — `list()` on a single item is wrong level.

---

### Common mistakes: sort_by chaining + collect placement

**`sort_by` returns `()` — can't chain off it:**
```rust
// WRONG — sort_by returns (), not the Vec
entries.sort_by(|a, b| b.1.cmp(&a.1)).iter()...

// CORRECT — two statements
entries.sort_by(|a, b| b.1.cmp(&a.1));
entries.iter().take(n)...
```
Same applies to: `sort`, `reverse`, `push`, `dedup` — all mutate in place and return `()`.

**`collect()` is the chain terminator — goes at the end, not inside `map`:**
```rust
// WRONG — collect() inside map closure
.map(|(name, _)| name.to_string().collect())

// CORRECT — collect() terminates the whole chain
.map(|(name, _)| name.to_string()).collect()
```

---

### Q: How does sort_by work?

`sort_by` takes a closure comparing two elements, returning `Ordering` (Less / Equal / Greater):

```rust
nums.sort_by(|a, b| a.cmp(b));  // ascending
nums.sort_by(|a, b| b.cmp(a));  // descending — swap a and b
```

**`sort_by_key`** — cleaner when sorting structs/tuples by a field:
```rust
players.sort_by_key(|&(_, score)| score);           // ascending
players.sort_by_key(|&(_, score)| Reverse(score));  // descending
```

**Decision rule:**
```
Primitives?              → .sort()
By one field?            → .sort_by_key(|x| x.field)
Descending one field?    → .sort_by_key(|x| Reverse(x.field))
Complex (multi-field)?   → .sort_by(|a, b| a.x.cmp(&b.x).then(a.y.cmp(&b.y)))
```

---

### Q: How does collect() compare to other languages?

Rust iterators are **lazy** — the chain is just a description. `collect()` is the trigger.

| Language | Lazy chain | Collect trigger |
|----------|-----------|-----------------|
| Rust | `.iter().map().filter()` | `.collect::<Vec<_>>()` |
| Python | `(x for x in v if ...)` generator | `list(gen)` |
| JS/TS | no lazy — `.map()` is already eager | — |
| C++20 | `v \| views::filter \| views::transform` | `\| ranges::to<vector>()` |

**Python:** `list()` is `collect()`. List comprehension `[x for x in v]` is eager collect inline.

**JS:** `.map().filter()` allocates a new array after **each step** — two passes, two allocations. Rust does one pass, one allocation at `collect()`.

**Why laziness matters:**
```rust
// only does 3 iterations total — stops early via .take()
let first_three_evens: Vec<i32> = (1..1_000_000)
    .filter(|x| x % 2 == 0)
    .take(3)
    .collect();  // [2, 4, 6]
```
JS equivalent would allocate 1M elements, filter to 500K, then take 3.

---

### Q: What does collect() do?

Pulls all values out of a lazy iterator and materialises them into a concrete collection. It's the trigger — nothing in the chain runs until `collect()` is called.

```rust
// this is just a description of work — nothing has run
let chain = v.iter().filter(|&&x| x > 2).map(|&x| x * 10);

// collect() runs the chain and builds the Vec
let result: Vec<i32> = chain.collect();  // [30, 40, 50]
```

**Builds many types** — the type annotation picks which:
```rust
let v: Vec<i32>             = iter.collect();
let set: HashSet<i32>       = iter.collect();          // deduplicates
let map: HashMap<&str, i32> = pairs_iter.collect();    // needs (k, v) pairs
let s: String               = chars_iter.collect();
let r: Result<Vec<i32>, _>  = strs.iter().map(|s| s.parse()).collect(); // short-circuits on Err
```

**Turbofish** when type can't be inferred: `iter.collect::<Vec<_>>()`

**Python analogy:** `collect()` is `list()` — the lazy generator is the chain, `list()` is what materialises it.

**Don't collect unnecessarily** — if you're just iterating for side effects or a single value, skip the allocation and use `for` / `for_each` / `.sum()` / `.fold()` directly.

---

### Q: What's the difference between borrowing and moving for iterables? Real-life examples?

Three methods, three ownership intentions:

| Method | Sugar | Yields | Collection after? |
|--------|-------|--------|------------------|
| `.iter()` | `&v` | `&T` | ✅ still alive |
| `.iter_mut()` | `&mut v` | `&mut T` | ✅ still alive, modified |
| `.into_iter()` | `v` | `T` | ❌ consumed/moved |

**Borrow `iter()`** — read data, keep collection alive:
```rust
let exists = players.iter().any(|&p| p == "Bob");
start_game(players);  // still works
```
Use for: validation, search, printing, building reports.

**Mutable borrow `iter_mut()`** — modify in place, no reallocation:
```rust
for price in prices.iter_mut() { *price *= 0.8; }  // 20% discount applied in place
```
Use for: normalising scores, applying transforms to a buffer.

**Move `into_iter()`** — done with it, transform into something new:
```rust
let emails: Vec<String> = raw_lines.into_iter()
    .map(|line| line.trim().to_lowercase())
    .collect();  // raw_lines is gone
```
Use for: type conversions, draining queues, pipeline stages, moving into threads.

**Decision rule:**
```
Need collection after?   → iter() / &v
Modify in place?         → iter_mut() / &mut v
Done, transforming?      → into_iter() / v
```

---

## Core Concepts

### Q: How does automatic variable dropping work?

Variables drop in **reverse declaration order at the end of their scope** (the closing `}`). Deterministic — not garbage collected.

```rust
fn main() {
    let a = String::from("a");
    let b = String::from("b");
    let c = String::from("c");
}
// c drops first, then b, then a — LIFO
```

**Scope** = the enclosing `{}` — function body, `if` block, `loop` body, or freestanding `{}`.

**Borrows end at last use, not at `}`** — Non-Lexical Lifetimes (NLL):
```rust
let mut v = vec![1, 2, 3];
let first = &v[0];       // borrow starts
println!("{}", first);   // last use — borrow ENDS HERE
v.push(4);               // ok — no active borrow
```

**`Drop` trait** = C++ destructor. Called automatically when value leaves scope. How `String` frees heap, `File` closes handle, `MutexGuard` releases lock. Rarely written by hand.

**`drop(x)`** = force early drop before scope ends. Essential for releasing locks and resolving borrow conflicts.

**Mental model:**
```
declaration    → memory allocated, resource acquired
last use       → borrow released (NLL)
scope closes } → Drop::drop() called, memory freed
```

This is RAII — same as C++, but compiler-enforced so you can't use a value after it's dropped.

---

### Q: Explain the borrow checker in simple terms

One rule underlies everything:

> **A value can have many readers OR one writer — never both at the same time.**

**The three rules:**
1. Any number of shared borrows (`&T`) at once — reads are free
2. Exactly ONE mutable borrow (`&mut T`) at a time
3. A mutable borrow and any shared borrow cannot coexist

**Library analogy:**
| Concept | Analogy |
|---------|---------|
| Owned value | You own the book — read it, write in it, give it away |
| `&T` shared borrow | Photocopy — anyone can read, nobody can change the original |
| `&mut T` mutable borrow | Checked out exclusively — one person, original locked for everyone else |
| Move | You gave the book away — you no longer have it |

**Why it exists** — this C++ code is UB that Rust refuses to compile:
```cpp
vector<int> v = {1, 2, 3};
auto& first = v[0];   // reference into v
v.push_back(4);       // may reallocate — first is now dangling
cout << first;        // silent crash
```

**Lifetimes** are the borrow checker tracking *how long* a borrow lives, to prevent returning references to dropped values.

**Diagnosing borrow errors — ask:**
1. Is something borrowed while something else tries to mutate it?
2. Did I move a value and then try to use the original?
3. Am I returning a reference to something about to be dropped?

---

## Tooling

### Q: How do I enable the Rust language server in Neovim and use completions?

LazyVim with `lang.rust` extra already sets up the full stack (rustaceanvim + Mason + nvim-cmp).
`rust-analyzer` must be installed — via `rustup component add rust-analyzer` or `:MasonInstall rust-analyzer`.
Verify it's attached to a buffer with `:LspInfo`.

**Completions** (nvim-cmp, auto-triggers as you type):

| Key | Action |
|-----|--------|
| `Tab` / `Ctrl+n` | next suggestion |
| `Shift+Tab` / `Ctrl+p` | previous suggestion |
| `Enter` / `Ctrl+y` | confirm |
| `Ctrl+e` | dismiss |

**LSP keys** (LazyVim defaults):

| Key | Action |
|-----|--------|
| `K` | hover docs |
| `gd` | go to definition |
| `gr` | find all references |
| `<leader>ca` | code actions / quick fixes |
| `<leader>cr` | rename symbol |
| `<leader>cf` | format (rustfmt) |
| `[d` / `]d` | prev/next diagnostic |

LazyVim uses **rustaceanvim** (not plain lspconfig) — adds `:RustLsp runnables` to run targets from nvim, and `K` renders docs inline.

---

## Chapter 04 — Collections

### Q: How does `.or_insert(0) += 1` work? What instincts from other languages apply?

Two things happen in one line:

```rust
*freq.entry(word.to_string()).or_insert(0) += 1;
//                                              ^ step 3: increment through the reference
//                            ^^^^^^^^^^^^^ step 2: returns &mut usize
//         ^^^^^^^^^^^^^^^^^^^              step 1: "give me a handle to this slot"
```

**C++ instinct:** this is exactly `map[key] += 1`

```cpp
freq[word] += 1;
// std::unordered_map::operator[] inserts a default-constructed value (0 for int) if missing,
// then returns a reference. You increment through that reference.
```

Rust's Entry API is the explicit version — C++ hides "insert if missing" inside `operator[]`. Rust makes you say it with `.or_insert(0)`.

**Python instinct:** `dict.setdefault()`

```python
freq.setdefault(word, 0)   # insert 0 if missing
freq[word] += 1            # then increment
```

`.or_insert(0)` is `setdefault` + "give me back a reference I can write through" — two steps collapsed into one.

**The `*` dereference** — explicit form:

```rust
let count = freq.entry(word.to_string()).or_insert(0);  // &mut usize
*count += 1;   // dereference, then increment
```

`&mut T` is closest to a C++ reference (`T&`). **`+=` does NOT auto-deref** — you must write `*ref += 1`, not `ref += 1`. Method calls auto-deref, but assignment operators don't. The `*` is required.

**Why Entry API exists at all:** Rust's borrow checker won't let you call `.get()` and then `.insert()` on the same map in the same scope — two separate borrows on a mutable value. Entry solves this by being a single borrow covering both operations.
