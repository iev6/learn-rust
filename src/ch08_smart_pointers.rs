// ============================================================
// Chapter 08 — Smart Pointers: Box, Rc, RefCell
// ============================================================
//
// Recall: every value in Rust has exactly ONE owner.
// Smart pointers let you bend that rule in controlled, safe ways.
//
//   Box<T>        — single owner, but on the HEAP. Enables recursive types.
//   Rc<T>         — SHARED ownership (reference-counted). Multiple readers.
//   RefCell<T>    — INTERIOR MUTABILITY. Borrow rules enforced at runtime.
//   Rc<RefCell<T>>— mutable shared state (the "shared_ptr + lock-free" idiom)
//
// All three implement Deref, so you can use them like regular references.
// They also implement Drop, which runs cleanup when the last owner is gone.

use std::rc::Rc;
use std::cell::RefCell;

// ── SECTION 1: Box<T> ───────────────────────────────────────
//
// Box<T> allocates T on the HEAP and gives you a single owning pointer.
//
// In C++: roughly `std::unique_ptr<T>` or `new T(...)` with RAII.
// In Python: every object is already heap-allocated — Box makes that explicit.
//
// When do you NEED Box?
//
//   1. Recursive types — a type that contains itself:
//
//        enum List {
//            Cons(i32, List),  // ERROR: List has infinite size
//        }
//
//      The compiler needs to know the size of List at compile time.
//      A List contains a List contains a List... — infinitely large.
//      Fix: Box<List> has a known size (just a pointer).
//
//   2. Trait objects — dynamic dispatch via `dyn Trait` (ch09+).
//      `Box<dyn Trait>` is a fat pointer: data ptr + vtable ptr.
//
//   3. Large values you want to move without copying.

// A recursive list (the classic Lisp-style cons cell):
#[allow(dead_code)]
enum List {
    Cons(i32, Box<List>),   // Box breaks the infinite-size cycle
    Nil,
}

fn box_demo() {
    // Simple heap allocation — usually unnecessary for primitives,
    // but illustrates the syntax:
    let b = Box::new(42);
    println!("b = {}", b);          // Deref coercion: Box<i32> → i32 automatically
    println!("b + 1 = {}", *b + 1); // explicit deref also works

    // Recursive list: 1 → 2 → 3 → Nil
    let list = List::Cons(1,
        Box::new(List::Cons(2,
            Box::new(List::Cons(3,
                Box::new(List::Nil))))));

    // Walk the list
    let mut current = &list;
    let mut values = vec![];
    loop {
        match current {
            List::Cons(val, next) => { values.push(*val); current = next; }
            List::Nil => break,
        }
    }
    println!("list: {:?}", values);

    // When b goes out of scope here, Box automatically frees the heap memory.
    // No manual delete/free needed. This is RAII — same as unique_ptr in C++.
}

// ── SECTION 2: Rc<T> ────────────────────────────────────────
//
// Rc<T> = Reference Counted — multiple OWNERS of the same heap value.
//
// In C++: `std::shared_ptr<T>` (but single-threaded only — no Arc yet).
// In Python: this is just how every object works under the hood (CPython
//             uses reference counting + cycle collector).
//
// Rules:
//   - Rc::clone(&x)   — bumps the reference count. Does NOT deep-copy the data.
//   - When count hits 0 → value is dropped.
//   - All Rc clones point to the SAME allocation.
//   - Rc is NOT Send — can't cross thread boundaries. (Arc is the thread-safe version.)
//
// Why can't you mutate through Rc?
//   If two owners could mutate simultaneously, you'd have a data race.
//   Rc only allows SHARED (immutable) references by default.
//   → To also mutate, wrap in RefCell (Section 3).

fn rc_demo() {
    let a = Rc::new(String::from("shared data"));
    println!("count after creating a: {}", Rc::strong_count(&a)); // 1

    let b = Rc::clone(&a);  // NOT a deep copy — just increments the count
    println!("count after cloning to b: {}", Rc::strong_count(&a)); // 2

    {
        let c = Rc::clone(&a);
        println!("count after cloning to c: {}", Rc::strong_count(&a)); // 3
        println!("c = {}", c);
    } // c dropped here — count goes back to 2
    println!("count after c drops: {}", Rc::strong_count(&a)); // 2

    // Both a and b still point to the same "shared data"
    println!("a: {}", a);
    println!("b: {}", b);
    // When a and b both drop, count → 0, memory freed.
}

// ── SECTION 3: RefCell<T> ───────────────────────────────────
//
// The borrow checker enforces:
//   - At most ONE mutable borrow at a time, OR
//   - Any number of immutable borrows
//   … at COMPILE TIME.
//
// RefCell<T> moves this enforcement to RUNTIME.
//
// Operations:
//   .borrow()      → returns Ref<T>   (like &T, panics if a mut borrow active)
//   .borrow_mut()  → returns RefMut<T> (like &mut T, panics if any borrow active)
//
// The Ref/RefMut guards hold a runtime lock. When they drop, the lock releases.
// If you violate the rules at runtime → PANIC (not a compile error).
//
// When do you need this?
//   - You have an immutable reference to something but need to mutate a field.
//   - Classic case: graph algorithms where nodes need to update neighbors.
//   - Mock objects in tests that need to record calls through a shared reference.

fn refcell_demo() {
    let data = RefCell::new(vec![1, 2, 3]);

    // Immutable borrow — like & but at runtime
    {
        let v = data.borrow();
        println!("data: {:?}", *v);
    } // borrow released here

    // Mutable borrow — like &mut but at runtime
    {
        let mut v = data.borrow_mut();
        v.push(4);
    } // mutable borrow released here

    println!("after push: {:?}", data.borrow());

    // Two immutable borrows at once — fine
    let r1 = data.borrow();
    let r2 = data.borrow();
    println!("r1={:?}, r2={:?}", *r1, *r2);
    drop(r1);
    drop(r2);

    // This would PANIC at runtime (not a compile error):
    // let _m1 = data.borrow_mut();
    // let _m2 = data.borrow_mut(); // thread 'main' panicked: already mutably borrowed
}

// ── SECTION 4: Rc<RefCell<T>> — mutable shared state ────────
//
// The most common smart pointer COMBO in competitive programming:
//
//   Rc<RefCell<T>>
//    ^    ^
//    |    └── interior mutability (can mutate even through shared ref)
//    └─────── multiple owners (reference counted)
//
// This gives you: multiple owners who can all mutate the shared value.
// In C++: roughly `shared_ptr<T>` where T has a mutex, but without the mutex
//         overhead (single-threaded safe).
//
// Pattern:
//   let node = Rc::new(RefCell::new(NodeData { ... }));
//   let alias = Rc::clone(&node);
//   alias.borrow_mut().field = new_value;  // mutate through the clone

#[derive(Debug)]
struct TreeNode {
    val: i32,
    children: Vec<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    fn new(val: i32) -> Rc<RefCell<TreeNode>> {
        Rc::new(RefCell::new(TreeNode { val, children: vec![] }))
    }

    fn add_child(parent: &Rc<RefCell<TreeNode>>, child: Rc<RefCell<TreeNode>>) {
        parent.borrow_mut().children.push(child);
    }
}

fn rc_refcell_demo() {
    let root   = TreeNode::new(1);
    let child1 = TreeNode::new(2);
    let child2 = TreeNode::new(3);
    let grand  = TreeNode::new(4);

    TreeNode::add_child(&child1, grand);
    TreeNode::add_child(&root, child1);
    TreeNode::add_child(&root, child2);

    // Print the tree
    fn print_tree(node: &Rc<RefCell<TreeNode>>, depth: usize) {
        let n = node.borrow();
        println!("{}val={}", "  ".repeat(depth), n.val);
        for child in &n.children {
            print_tree(child, depth + 1);
        }
    }
    print_tree(&root, 0);
}

// ── SECTION 5: Your turn — graph with shared nodes ──────────
//
// Implement an undirected graph where each node has a value and
// a list of neighbors. Because neighbors are SHARED (an edge goes
// both ways), we need Rc. Because we'll add neighbors after creation,
// we need RefCell.
//
// Each node: Rc<RefCell<Node>>
// Node.neighbors: Vec<Rc<RefCell<Node>>>
//
// Implement:
//   Node::new(val: i32) -> Rc<RefCell<Node>>
//   connect(a, b)  — adds b to a's neighbors AND a to b's neighbors
//
// Then build this graph and print each node's value + neighbor values:
//   0 -- 1
//   |    |
//   2 -- 3

#[derive(Debug)]
struct Node {
    val: i32,
    neighbors: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(val: i32) -> Rc<RefCell<Node>> {
        // TODO: create a new Node wrapped in Rc<RefCell<>>
        todo!()
    }
}

fn connect(a: &Rc<RefCell<Node>>, b: &Rc<RefCell<Node>>) {
    // TODO: add b to a's neighbors, and a to b's neighbors
    // ~2 lines: borrow_mut() each, push a clone of the other
    todo!()
}

fn graph_demo() {
    let n0 = Node::new(0);
    let n1 = Node::new(1);
    let n2 = Node::new(2);
    let n3 = Node::new(3);

    connect(&n0, &n1);
    connect(&n0, &n2);
    connect(&n1, &n3);
    connect(&n2, &n3);

    for node in [&n0, &n1, &n2, &n3] {
        let n = node.borrow();
        let neighbor_vals: Vec<i32> = n.neighbors.iter()
            .map(|nb| nb.borrow().val)
            .collect();
        println!("node {} → neighbors {:?}", n.val, neighbor_vals);
    }
}

pub fn run_chapter_08() {
    println!("\n═══ Box<T> ═══");
    box_demo();

    println!("\n═══ Rc<T> ═══");
    rc_demo();

    println!("\n═══ RefCell<T> ═══");
    refcell_demo();

    println!("\n═══ Rc<RefCell<T>> — Tree ═══");
    rc_refcell_demo();

    println!("\n═══ Graph (your turn) ═══");
    graph_demo();
}
