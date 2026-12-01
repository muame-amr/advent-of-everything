# Rust Programming Language Cheatsheet & Core Concepts

A practical reference for Rust—focused on the mental models that matter most (ownership, borrowing, dereferencing, pointers, lifetimes) plus everyday syntax and Advent of Code idioms.

---

## Table of Contents

1. [Core Concepts (The Important Stuff)](#1-core-concepts-the-important-stuff)
   - [Ownership, Move, Copy & Clone](#ownership-move-copy--clone)
   - [Borrowing & References (`&T` and `&mut T`)](#borrowing--references-t-and-mut-t)
   - [Dereferencing (`*`) & Deref Coercion](#dereferencing--and-deref-coercion)
   - [Pointers & Smart Pointers](#pointers--smart-pointers)
   - [Lifetimes (`'a`)](#lifetimes-a)
2. [Types, Strings & Mutability](#2-types-strings--mutability)
3. [Control Flow, Enums & Pattern Matching](#3-control-flow-enums--pattern-matching)
4. [Error Handling (`Option` & `Result`)](#4-error-handling-option--result)
5. [Structs, Traits & Generics](#5-structs-traits--generics)
6. [Collections & Iterators](#6-collections--iterators)
7. [Advent of Code Quick Patterns](#7-advent-of-code-quick-patterns)

---

## 1. Core Concepts (The Important Stuff)

### Ownership, Move, Copy & Clone

Every value in Rust has **one owner** at a time. When the owner goes out of scope, the value is dropped (freed) automatically—no garbage collector needed.

- **Move (default for heap types like `String`, `Vec`, `HashMap`):**
  Assigning or passing by value *transfers* ownership. The old variable becomes invalid.
  ```rust
  let s1 = String::from("hello");
  let s2 = s1; // s1 is MOVED into s2
  // println!("{s1}"); // Compile error: value borrowed after move
  ```
- **Copy (stack-only primitive types like `i32`, `f64`, `bool`, `char`, tuples of `Copy` types):**
  Types implementing the `Copy` trait are cheaply bitwise-copied instead of moved.
  ```rust
  let x = 5;
  let y = x; // x is COPIED; both x and y are valid
  ```
- **Clone (explicit deep copy):**
  Duplicates heap data explicitly when you actually want two independent owners.
  ```rust
  let s1 = String::from("hello");
  let s2 = s1.clone(); // both s1 and s2 own separate heap buffers
  ```

---

### Borrowing & References (`&T` and `&mut T`)

Instead of transferring ownership, you can **borrow** a value using a reference. References are non-owning pointers guaranteed to be valid (never null, never dangling).

| Syntax | Name | Meaning |
| :--- | :--- | :--- |
| `&T` | Shared (immutable) reference | Read-only access. Many can exist at once. |
| `&mut T` | Exclusive (mutable) reference | Read/write access. Only **one** can exist at a time. |

#### The Golden Rule of Borrowing (Aliasing XOR Mutability)
At any given point in time, for a piece of data you can have **either**:
- **Any number** of `&T` (shared references), **OR**
- **Exactly one** `&mut T` (mutable reference), and no `&T`.

```rust
let mut s = String::from("hello");

let r1 = &s;     // OK
let r2 = &s;     // OK: multiple shared borrows
println!("{r1} {r2}");
// r1 and r2 are no longer used after this line (Non-Lexical Lifetimes)

let r3 = &mut s; // OK: previous shared borrows are finished
r3.push_str(" world");
```

> **Tip:** Rust uses Non-Lexical Lifetimes (NLL)—a borrow ends at its **last use**, not at the closing `}` of the block.

---

### Dereferencing (`*`) and Deref Coercion

A reference `&T` points to a value of type `T`. **Dereferencing** with `*` follows the reference/pointer to reach the underlying value.

#### 1. Explicit Dereferencing (`*`)
```rust
let mut x = 10;
let r: &mut i32 = &mut x;

*r += 5; // dereference r to mutate x
assert_eq!(*r, 15);
assert_eq!(x, 15);
```

Common place you'll see `*` in practice (iterating over references):
```rust
let nums = vec![1, 2, 3];
for n in &nums {
    // n has type &i32
    let doubled = *n * 2; // dereference to get i32
}

// Or destructure the reference directly in the pattern:
for &n in &nums {
    // n has type i32 (works because i32 is Copy)
    let doubled = n * 2;
}
```

#### 2. Auto-Dereferencing (`.` Method Calls)
You rarely write `(*x).method()` in Rust. When calling a method with `.`, Rust automatically inserts `&`, `&mut`, or `*` as needed to match the method's receiver (`self`, `&self`, `&mut self`).

```rust
let s = String::from("hi");
let r = &&s;
let len = r.len(); // Rust auto-derefs &&String -> &String -> &str
```

#### 3. Deref Coercion
Types implementing the `Deref` trait automatically coerce when passed to functions expecting the target reference type:
- `&String` → `&str`
- `&Vec<T>` → `&[T]`
- `&Box<T>` → `&T`

```rust
fn print_len(s: &str) {
    println!("{}", s.len());
}

let owned = String::from("rust");
print_len(&owned); // &String automatically coerces to &str
```

> **Best practice:** Write function parameters taking `&str` instead of `&String`, and `&[T]` instead of `&Vec<T>`. They accept both owned and borrowed inputs seamlessly.

---

### Pointers & Smart Pointers

Rust has several pointer types depending on ownership, mutability, and thread safety:

| Type | Ownership | Allocation | Use Case |
| :--- | :--- | :--- | :--- |
| `&T` / `&mut T` | Borrowed (none) | Any | Default way to pass data without moving it. |
| `Box<T>` | Single owner | Heap | Heap allocation, recursive types (linked lists/trees), trait objects (`Box<dyn Trait>`). |
| `Rc<T>` | Shared (ref-counted) | Heap | Multiple owners in **single-threaded** code (immutable by default). |
| `Arc<T>` | Shared (atomic ref-counted) | Heap | Multiple owners across **threads**. |
| `RefCell<T>` | Single owner | Inline | **Interior mutability** (runtime borrow checking) in single-threaded code; often paired as `Rc<RefCell<T>>`. |
| `Mutex<T>` / `RwLock<T>` | Single owner | Inline | Thread-safe interior mutability; often paired as `Arc<Mutex<T>>`. |
| `Cow<'a, T>` | Borrowed or Owned | Any | Clone-on-write: avoids allocating unless mutation is needed. |
| `*const T` / `*mut T` | None (raw pointer) | Any | FFI / low-level systems code. Dereferencing requires `unsafe { ... }`. |

#### Quick Smart Pointer Examples
```rust
// Box: recursive enum (needs known size at compile time)
enum List {
    Cons(i32, Box<List>),
    Nil,
}

// Rc + RefCell: shared mutable state (single-threaded)
use std::cell::RefCell;
use std::rc::Rc;

let shared = Rc::new(RefCell::new(vec![1, 2]));
let a = Rc::clone(&shared);
a.borrow_mut().push(3);
assert_eq!(*shared.borrow(), vec![1, 2, 3]);
```

---

### Lifetimes (`'a`)

Lifetimes are how the compiler proves that **no reference outlives the data it points to**. They don't change how long a value lives—they only *describe* relationships between references.

#### When you need to annotate lifetimes
Most of the time Rust infers them (**lifetime elision**). You only write `'a` when the compiler can't tell which input reference an output reference borrows from:

```rust
// The returned &str lives at least as long as the shorter of x and y
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

#### Structs holding references
If a struct stores a reference, it must declare a lifetime parameter:
```rust
struct Excerpt<'a> {
    part: &'a str, // Excerpt cannot outlive the string `part` points to
}
```

#### `'static` Lifetime
Means the reference can live for the entire duration of the program (e.g., string literals `let s: &'static str = "hello";`), or a type owns all its data and contains no non-static references (`T: 'static`).

---

## 2. Types, Strings & Mutability

```rust
// Variables are immutable by default
let x = 5;
let mut y = 10;
y += 1;

// Shadowing (re-binding with the same name, can change type)
let x = x.to_string();

// Constants (must be type-annotated, compile-time evaluated)
const MAX_POINTS: u32 = 100_000;
```

### Common Primitive & Compound Types
- **Integers:** `i8`, `i16`, `i32` (default), `i64`, `i128`, `isize` (pointer-sized); unsigned: `u8`, `u16`, `u32`, `u64`, `u128`, `usize` (indexing)
- **Floats:** `f32`, `f64` (default)
- **Other primitives:** `bool`, `char` (4-byte Unicode scalar value)
- **Tuples:** `let t: (i32, &str) = (1, "a");` access via `t.0`, `t.1` or destructure `let (a, b) = t;`
- **Arrays (fixed size, stack):** `let arr: [i32; 3] = [1, 2, 3];` or `[0; 100]`
- **Slices (borrowed view):** `&[i32]` — e.g. `&arr[1..3]`

### `String` vs `&str`
| Type | What it is | When to use |
| :--- | :--- | :--- |
| `String` | Owned, growable, heap-allocated UTF-8 string | Struct fields, returning newly constructed strings, mutating text |
| `&str` | Borrowed string slice (view into a `String` or literal) | Function arguments, read-only views, literals |

```rust
let literal: &str = "hello";
let mut owned: String = String::from("hello"); // or "hello".to_string()
owned.push_str(" world");
let slice: &str = &owned[0..5]; // "hello" (byte-indexed; be careful with non-ASCII!)
```

---

## 3. Control Flow, Enums & Pattern Matching

Everything in Rust (except statements ending in `;`) is an **expression** that returns a value.

```rust
let label = if x > 0 { "pos" } else { "non-pos" };

// Loop with return value
let mut count = 0;
let result = loop {
    count += 1;
    if count == 10 {
        break count * 2;
    }
};

// Ranges
for i in 0..5 {}   // 0, 1, 2, 3, 4
for i in 0..=5 {}  // 0, 1, 2, 3, 4, 5
```

### `match`, `if let`, and `let ... else`
```rust
enum Direction {
    North,
    South,
    Move { x: i32, y: i32 },
}

match dir {
    Direction::North => println!("up"),
    Direction::South => println!("down"),
    Direction::Move { x, y } if x == 0 => println!("vertical {y}"),
    Direction::Move { x, y } => println!("({x}, {y})"),
}

// Match only one variant cleanly
if let Some(val) = maybe_val {
    println!("{val}");
}

// Early return if pattern doesn't match (very clean!)
let Some(val) = maybe_val else {
    return;
};
```

---

## 4. Error Handling (`Option` & `Result`)

Rust has no `null` and no exceptions. It uses two enums:
- `Option<T>`: `Some(T)` | `None` (presence or absence)
- `Result<T, E>`: `Ok(T)` | `Err(E)` (success or failure)

### Common Combinators & `?`
```rust
// `?` unwraps Ok/Some or returns Err/None early from the function
fn read_first_number(path: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let first = text.lines().next().ok_or("empty file")?;
    let num: i32 = first.trim().parse()?;
    Ok(num)
}

// Useful methods on Option / Result
opt.unwrap();                 // panics on None (fine in AoC/tests)
opt.expect("missing value");  // panics with message
opt.unwrap_or(0);             // default value
opt.unwrap_or_else(|| calc());// lazy default
opt.map(|x| x * 2);           // transform inner value
opt.and_then(|x| checked(x)); // chain operations returning Option
res.ok();                     // Result<T, E> -> Option<T>
opt.ok_or("err msg");         // Option<T> -> Result<T, &str>
```

---

## 5. Structs, Traits & Generics

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    // Associated function (constructor)
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    // Method borrowing self
    fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }

    // Method mutating self
    fn translate(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }
}
```

### Traits & Generics
```rust
trait Summary {
    fn summarize(&self) -> String;
}

// Static dispatch (monomorphized, zero runtime cost)
fn notify(item: &impl Summary) {
    println!("{}", item.summarize());
}

// Equivalent generic syntax with where clause
fn notify_two<T>(a: &T, b: &T)
where
    T: Summary + std::fmt::Debug,
{
    println!("{:?}: {}", a, b.summarize());
}

// Dynamic dispatch (vtable, allows heterogeneous collections like Vec<Box<dyn Summary>>)
fn notify_dyn(item: &dyn Summary) {
    println!("{}", item.summarize());
}
```

---

## 6. Collections & Iterators

### Common Collections (`std::collections`)
- `Vec<T>`: dynamic array (`push`, `pop`, `len`, `is_empty`, `sort`, `dedup`)
- `HashMap<K, V>`: hash table
- `HashSet<T>`: hash set (`insert`, `contains`, `union`, `intersection`)
- `VecDeque<T>`: double-ended queue (`push_back`, `pop_front` — great for BFS!)
- `BinaryHeap<T>`: max-heap (`Reverse(x)` from `std::cmp::Reverse` turns it into a min-heap for Dijkstra!)

```rust
use std::collections::HashMap;

let mut counts: HashMap<&str, usize> = HashMap::new();
for word in ["a", "b", "a"] {
    // Entry API: insert 0 if missing, get &mut usize, dereference & increment
    *counts.entry(word).or_insert(0) += 1;
}
```

### The Three Iterator Methods
| Method | Yields | Ownership |
| :--- | :--- | :--- |
| `v.iter()` | `&T` | Borrows collection immutably |
| `v.iter_mut()` | `&mut T` | Borrows collection mutably |
| `v.into_iter()` | `T` | Consumes (moves) collection |

> **Tip:** Use `.copied()` (for `Copy` types) or `.cloned()` to turn an iterator of `&T` into an iterator of `T`.

### Essential Iterator Combinators
```rust
let nums = vec![1, 2, 3, 4, 5];

let sum_even_squares: i32 = nums
    .iter()
    .copied()                // &i32 -> i32
    .filter(|&x| x % 2 == 0)
    .map(|x| x * x)
    .sum();

// Collecting with turbofish syntax ::<Type>
let doubled = nums.iter().map(|x| x * 2).collect::<Vec<_>>();

// Other super handy adapters:
// .enumerate()          -> (index, item)
// .zip(other)           -> pairs elements
// .windows(2)           -> sliding windows on slices (&[T])
// .chunks(3)            -> non-overlapping chunks on slices
// .filter_map(|x| ...)  -> filter + unwrap Option in one step
// .flat_map(|x| ...)    -> map + flatten nested iterators
// .fold(init, |acc, x| ...) -> custom accumulation
// .any(|x| ...) / .all(|x| ...) -> boolean checks
```

---

## 7. Advent of Code Quick Patterns

### Reading & Parsing Input
```rust
// Read from file at runtime
let input = std::fs::read_to_string("input.txt").expect("failed to read input");

// Or embed at compile time (relative to current .rs file)
const INPUT: &str = include_str!("../input.txt");

// Parse whitespace-separated numbers on a line
let nums: Vec<i64> = "10 20 30"
    .split_whitespace()
    .map(|s| s.parse::<i64>().unwrap())
    .collect();

// Parse sections separated by blank lines
for block in input.trim().split("\n\n") {
    for line in block.lines() {
        // ...
    }
}
```

### 2D Grid Navigation (Safe Bounds Checking)
```rust
let grid: Vec<Vec<u8>> = input.lines().map(|l| l.as_bytes().to_vec()).collect();
let rows = grid.len();
let cols = grid[0].len();

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

let (r, c) = (0usize, 0usize);
for (dr, dc) in DIRS {
    if let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
        if nr < rows && nc < cols {
            let cell = grid[nr][nc];
        }
    }
}
```

### Quick Debugging
```rust
let x = 42;
dbg!(x);          // prints [src/main.rs:2:5] x = 42 to stderr
println!("{x:?}"); // Debug format
println!("{x:#?}"); // Pretty-printed Debug format
```
