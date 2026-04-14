---
name: rust-lesson-plan
description: Full curriculum plan for Giri's Rust learning — tracks chapters, concepts, completion, and HTML doc links
type: project
---

# Rust Curriculum — Medium-Level Competitive Programmer

**Student profile:** Python + C/C++ + JS/TS background. 10+ hrs/week. Target: both Codeforces/LC-style algorithms AND systems/perf.

**Teaching approach:** Use C/C++ analogies for memory (ownership ≈ RAII), Python analogies for ergonomics (iterators, closures). Skip basics. Go deep on trade-offs.

## Chapters

| # | Title | Status | HTML |
|---|-------|--------|------|
| 01 | Variables, Ownership & Control Flow | ✅ Complete | docs/chapter-01.html |
| 02 | Structs, Enums & Option&lt;T&gt; | ✅ Complete | docs/chapter-02.html |
| 03 | Traits & Generics | ✅ Complete | docs/chapter-03.html |
| 04 | Collections: Vec, HashMap, BTreeMap | ✅ Complete | docs/chapter-04.html |
| 05 | Iterators & Closures | ✅ Complete | docs/chapter-05.html |
| 06 | Error Handling: Result, Option, ? | ✅ Complete | docs/chapter-06.html |
| 07 | Lifetimes & References | ✅ Complete | docs/chapter-07.html |
| 08 | Smart Pointers: Box, Rc, RefCell | 🔲 Not started | docs/chapter-08.html |
| 09 | Algorithms & Data Structures in Rust | 🔲 Not started | docs/chapter-09.html |
| 10 | Competitive Programming Patterns | 🔲 Not started | docs/chapter-10.html |
| A  | Appendix: Rust in Neovim (LazyVim) | ✅ Complete | docs/appendix-nvim.html |

## Per-Chapter Concept Log

### Chapter 01 — Complete
Concepts taught: `let`/`let mut`, type inference, `u32`/`&str`/`String`, ownership, borrowing (`&mut`), shadowing, `loop`, `match`, `if/else` as expressions, `-> return type`, expression-vs-statement (semicolon rule), `Result`/`Ok`/`Err`, external crates via Cargo, compilation pipeline.

Student responses:
- Asked good question about semicolons and return values immediately after writing the code — caught the compile error themselves before explanation.
- Engaged well with the ownership distinction between &str and String.

### Chapter 06 — Complete
Concepts taught: `Option<T>` (Some/None), `Vec::get()` returning `Option<&T>`, `.copied()`, `if let`, `.map()`, `.and_then()`, `.unwrap_or()`, `.unwrap_or_else()`, `.expect()`, `Result<T,E>` (Ok/Err), `.is_ok()`/`.is_err()` borrowing vs consuming, `.map_err()`, `.ok()`, `?` operator expansion, chaining `?` through multiple steps, turbofish `::<Type>`, `_` wildcard, `collect::<Result<Vec<_>,_>>()` short-circuit pattern, `todo!()` macro.

Student responses:
- Implemented `parse_line` correctly in one attempt — logic was right, single typo: `parse::<>i32()` instead of `parse::<i32>()` (type outside angle brackets).
- Asked good questions: turbofish usage and when annotation vs turbofish is appropriate.

### Chapter 05 — Complete
Concepts taught: `iter()` / `iter_mut()` / `into_iter()` ownership distinction, for-loop sugar (`&v` / `&mut v` / `v`), closures (syntax, `Fn`/`FnMut`/`FnOnce`, capture modes, `move`), lazy adapter chain (`map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `fold`), consumers (`collect`, `sum`, `count`, `any`, `all`, `for_each`), `collect()` into multiple types, `sort_by` returns `()` (can't chain), `sort_by_key`, `Reverse`, multi-key sort with `.then()` / `.then_with()`, `collect()` level vs `map()` level.

Student responses:
- Implemented `top_n` with correct logic but two bugs: chained off `sort_by` (returns `()`), and placed `collect()` inside the `map` closure. Both fixed after compiler errors.
- Asked good conceptual questions: borrow checker, automatic dropping, iter borrow vs move, what `collect()` does, language comparisons for laziness, multi-dimensional sort, why `collect()` can't live inside `map`.

### Chapter 04 — Complete
Concepts taught: `Vec::new()`, `Vec::with_capacity()`, `vec![]`, `push`/`pop`/`sort`/`dedup`/`retain`, `v[i]` (panic) vs `v.get(i)` (Option), slices `&[T]`, `drop` vs `let _ =` for ending borrows, `HashMap` creation/insert/get/iteration, overwrite vs entry, Entry API (`or_insert`), `*ref += 1` (no auto-deref on `+=`), `BTreeMap` sorted iteration, `iter().rev()`, `range()`, min/max via `.keys().next()`, `collect::<BTreeMap<_,_>>()` trick.

Student responses:
- Implemented `frequency_counter` correctly on first try, missing only the `*` dereference.
- Asked good question about `or_insert(0) += 1` — drew C++/Python analogies immediately.
- Caught that `+=` doesn't auto-deref after a compile error (reinforced correctly).

## Trigger Rules (for Claude)
- After every session with 3+ new concepts: generate/update the chapter HTML and update status in this file.
- Tag each HTML chapter with its chapter number in the lesson-plan tracker page.
- At start of each session: read this file and resume from last incomplete chapter.
