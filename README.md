# Rust Cheat Sheet: Ownership, Borrowing, Traits, Enums, Error Handling, Iterators and Cargo

**rust-cheatsheet** is a practical Rust programming cheat sheet for developers learning Rust or coming back to it. It explains ownership, borrowing and lifetimes with short examples, then covers structs, enums and pattern matching, traits and generics, error handling with `Result` and `?`, iterators and closures, collections, smart pointers (`Box`, `Rc`, `RefCell`, `Arc`), threads and async basics, modules, testing, and the Cargo commands you use every day.

All larger examples are a real crate in [`src/`](src) with unit tests (`cargo test`), checked on stable Rust with Clippy.

> Last reviewed: December 2026, against Rust 1.100 stable (edition 2024). Rust ships a new stable release every six weeks; check [releases.rs](https://releases.rs/) or the [Rust blog](https://blog.rust-lang.org/) for the current version.

```sh
git clone https://github.com/Ralpberry-Labs/rust-cheatsheet
cd rust-cheatsheet
cargo test
cargo clippy --all-targets
```

## Table of Contents

- [Setup and Tooling](#setup-and-tooling)
- [Variables and Basic Types](#variables-and-basic-types)
- [Control Flow](#control-flow)
- [Functions and Closures](#functions-and-closures)
- [Ownership](#ownership)
- [Borrowing and References](#borrowing-and-references)
- [Lifetimes](#lifetimes)
- [Strings: String vs &str](#strings-string-vs-str)
- [Structs and Methods](#structs-and-methods)
- [Enums and Pattern Matching](#enums-and-pattern-matching)
- [Option and Result](#option-and-result)
- [Error Handling](#error-handling)
- [Traits](#traits)
- [Generics](#generics)
- [Iterators](#iterators)
- [Collections](#collections)
- [Smart Pointers](#smart-pointers)
- [Concurrency](#concurrency)
- [Async Rust](#async-rust)
- [Modules, Crates and Visibility](#modules-crates-and-visibility)
- [Testing and Documentation](#testing-and-documentation)
- [Cargo Cheat Sheet](#cargo-cheat-sheet)
- [Macros You Use Daily](#macros-you-use-daily)
- [Common Compiler Errors and Fixes](#common-compiler-errors-and-fixes)
- [Popular Crates by Task](#popular-crates-by-task)
- [Rust vs Other Languages](#rust-vs-other-languages)
- [Editions and Recent Features](#editions-and-recent-features)
- [FAQ](#faq)
- [Where to Go Next](#where-to-go-next)
- [Contributing](#contributing)
- [License](#license)
- [More free resources](#more-free-resources)

## Setup and Tooling

Install with [rustup](https://rustup.rs/), the official toolchain installer:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # macOS / Linux
rustup update                    # update to the latest stable
rustup component add clippy rustfmt rust-analyzer
rustup toolchain install nightly # optional
rustup override set nightly      # use nightly in this folder only
rustup target add wasm32-unknown-unknown aarch64-unknown-linux-gnu
rustc --version; cargo --version
```

On Windows, download `rustup-init.exe` from rustup.rs (it needs the MSVC build tools).

```sh
cargo new hello          # binary crate (src/main.rs)
cargo new --lib mylib    # library crate (src/lib.rs)
cd hello
cargo run                # build + run (debug)
cargo run --release      # optimized
cargo check              # type-check only: fastest feedback
cargo fmt                # format
cargo clippy             # lints
cargo test
```

Editor: install **rust-analyzer** (VS Code extension, or any LSP client). It gives inline types, completion and quick fixes, and it is the single biggest productivity boost when learning Rust.

## Variables and Basic Types

```rust
let x = 5;               // immutable by default
let mut y = 10;          // mutable
y += 1;
let z: i64 = 1_000_000;  // type annotation, underscores for readability
const MAX: u32 = 100;    // compile-time constant, type required
static GREETING: &str = "hi"; // one fixed address for the whole program

let x = x * 2;           // shadowing: a new variable with the same name
let spaces = "   ";
let spaces = spaces.len(); // shadowing can change the type
```

| Type | Examples | Notes |
|---|---|---|
| Signed integers | `i8 i16 i32 i64 i128 isize` | `i32` is the default |
| Unsigned integers | `u8 u16 u32 u64 u128 usize` | `usize` for indexes and lengths |
| Floats | `f32 f64` | `f64` is the default |
| Boolean | `bool` | `true`, `false` |
| Character | `char` | 4 bytes, one Unicode scalar: `'a'`, `'é'`, `'😀'` |
| Tuple | `(i32, f64, char)` | `t.0`, destructure with `let (a, b, c) = t;` |
| Array | `[i32; 3]` | Fixed size on the stack: `[0; 3]` |
| Slice | `&[i32]`, `&str` | View into contiguous data |
| Unit | `()` | "Nothing", the return type of functions without a value |
| Never | `!` | Functions that never return (`panic!`, `loop {}`) |

Number literals: `98_222`, `0xff`, `0o77`, `0b1111_0000`, `b'A'` (u8), `1e6`, `2.5f32`, `42u8`.

Integer overflow panics in debug builds and wraps in release builds. Be explicit when it matters:

```rust
let a: u8 = 250;
a.checked_add(10);     // None
a.wrapping_add(10);    // 4
a.saturating_add(10);  // 255
a.overflowing_add(10); // (4, true)
```

Casting: `let n = 3.9_f64 as i32; // 3 (truncates)`. Prefer `i64::from(x)` and `u8::try_from(x)?` for lossless or checked conversions.

## Control Flow

`if`, `match`, `loop` and blocks are expressions: they produce values.

```rust
let status = if score >= 50 { "pass" } else { "fail" };

let mut count = 0;
let result = loop {
    count += 1;
    if count == 10 {
        break count * 2;          // loop can return a value
    }
};

while n > 0 { n -= 1; }

for i in 0..5 {}                  // 0,1,2,3,4
for i in 0..=5 {}                 // inclusive
for i in (0..10).rev().step_by(2) {}
for (i, item) in items.iter().enumerate() {}

'outer: for row in grid {
    for cell in row {
        if cell == target { break 'outer; }
    }
}

let label = match n {
    0 => "zero",
    1..=9 => "small",
    _ => "big",
};
```

## Functions and Closures

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b                     // last expression without ; is the return value
}

fn early(n: i32) -> i32 {
    if n < 0 {
        return 0;             // explicit early return
    }
    n
}

// Closures capture their environment
let factor = 3;
let times = |x: i32| x * factor;          // borrows factor
let mut total = 0;
let mut add_to = |x| total += x;           // mutably borrows total
add_to(5);
let owned = String::from("hi");
let take = move || owned.len();           // `move` takes ownership

// Closure traits
fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(v) }       // call many times, no mutation
fn apply_mut<F: FnMut()>(mut f: F) { f(); f(); }                // may mutate captured state
fn apply_once<F: FnOnce() -> String>(f: F) -> String { f() }    // may consume captured values

// Returning closures
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
fn boxed_adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n)
}
```

## Ownership

The three rules:

1. Each value has exactly one owner.
2. When the owner goes out of scope, the value is dropped (memory freed, files closed).
3. Assigning or passing a value **moves** ownership, unless the type is `Copy`.

```rust
let s1 = String::from("hello");
let s2 = s1;                 // move: s1 is no longer valid
// println!("{s1}");         // error[E0382]: borrow of moved value: `s1`

let s3 = s2.clone();         // explicit deep copy: both valid

let a = 5;
let b = a;                   // i32 is Copy: both valid

fn takes(s: String) {}       // takes ownership, drops at the end
fn borrows(s: &str) {}       // borrows: caller keeps ownership

let name = String::from("Ada");
borrows(&name);
takes(name);                 // name moved here
```

| Copy (bitwise copy, original stays valid) | Move (ownership transfers) |
|---|---|
| Integers, floats, `bool`, `char` | `String`, `Vec<T>`, `Box<T>`, `HashMap` |
| Shared references `&T` | `&mut T` (reborrowed implicitly in calls) |
| Tuples/arrays of Copy types | Structs and enums, unless they `#[derive(Clone, Copy)]` and all fields are Copy |

Tested examples: [`src/ownership.rs`](src/ownership.rs).

## Borrowing and References

The borrowing rules, checked at compile time:

- Any number of shared references `&T`, **or**
- exactly one mutable reference `&mut T`,
- and references must never outlive the value they point to.

```rust
let mut v = vec![1, 2, 3];

let first = &v[0];           // shared borrow
// v.push(4);                // error[E0502]: cannot borrow `v` as mutable while borrowed
println!("{first}");         // last use of `first`: the borrow ends here
v.push(4);                   // ok now (non-lexical lifetimes)

fn add_one(values: &mut Vec<i32>) {
    for x in values.iter_mut() {
        *x += 1;             // dereference to modify
    }
}
add_one(&mut v);
```

Why `v.push` is rejected while `first` is alive: pushing may reallocate the vector, which would leave `first` pointing at freed memory. The borrow checker prevents this whole class of bug.

Prefer borrowed parameter types:

| Instead of | Accept | Because |
|---|---|---|
| `&String` | `&str` | Works with `String`, literals and slices |
| `&Vec<T>` | `&[T]` | Works with vectors, arrays and slices |
| `&Box<T>` | `&T` | Less indirection |
| `String` (when you only read) | `&str` or `impl AsRef<str>` | Caller keeps ownership |

## Lifetimes

Lifetimes are names for how long references are valid. The compiler infers most of them (lifetime elision). You write them when a function returns a reference and the compiler cannot tell which input it borrows from, and when a struct holds a reference.

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

struct Parser<'a> {
    input: &'a str,          // a Parser cannot outlive the text it parses
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str { self.input }
}

let s: &'static str = "lives for the whole program";
```

Elision rules (so you know when you do not need annotations):

1. Each reference parameter gets its own lifetime.
2. If there is exactly one input lifetime, it is assigned to all output references.
3. If there is a `&self` or `&mut self`, its lifetime is assigned to all output references.

`T: 'static` in a bound means "T contains no non-static references" (it may be an owned `String`), not "T lives forever". Tested: [`src/lifetimes.rs`](src/lifetimes.rs).

When lifetimes get painful, often the fix is to own the data (`String` instead of `&str` in a struct) or to clone a little. Optimize later.

## Strings: String vs &str

| | `String` | `&str` |
|---|---|---|
| Ownership | Owned, heap-allocated, growable | Borrowed view (pointer + length) |
| Mutable | Yes, with `mut` | No |
| Literals | `String::from("hi")`, `"hi".to_string()` | `"hi"` |
| Use as parameter | When you need to keep or modify it | Almost always for reading |

```rust
let mut s = String::from("hello");
s.push(' ');
s.push_str("world");
let t = format!("{s}!");            // build strings
let slice: &str = &s[0..5];         // byte range: must fall on char boundaries
s.len();                            // bytes, not characters
s.chars().count();                  // characters (Unicode scalar values)
s.contains("wor"); s.starts_with("he"); s.replace("l", "L");
s.split(' ').collect::<Vec<_>>();
s.split_whitespace(); s.lines(); s.trim();
s.to_uppercase(); s.to_lowercase();
"42".parse::<i32>();               // Result<i32, ParseIntError>
s.split_once('=');                  // Option<(&str, &str)>
s.char_indices();
s.as_bytes();                       // &[u8]
String::from_utf8(bytes)?;          // Result<String, FromUtf8Error>
```

Indexing a string by integer (`s[0]`) does not compile, because UTF-8 characters vary in length. Use `s.chars().nth(0)` or byte slicing.

Other string types: `OsString`/`&OsStr` (OS paths and env vars), `PathBuf`/`&Path` (file paths), `CString`/`&CStr` (C interop), `Cow<'_, str>` (borrowed or owned).

## Structs and Methods

```rust
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    email: String,
    active: bool,
}

struct Point(i32, i32);   // tuple struct
struct Marker;            // unit struct

impl User {
    // associated function (no self): constructor by convention
    fn new(name: &str, email: &str) -> Self {
        Self { name: name.to_string(), email: email.to_string(), active: true }
    }

    fn display_name(&self) -> &str { &self.name }       // borrow
    fn deactivate(&mut self) { self.active = false; }    // mutable borrow
    fn into_email(self) -> String { self.email }         // consumes self
}

let mut u = User::new("Ada", "ada@example.com");
u.deactivate();
let u2 = User { email: "other@example.com".into(), ..u.clone() };  // struct update syntax
let User { name, .. } = u2;                                       // destructure
println!("{u:?}");    // Debug
println!("{u:#?}");   // pretty Debug
```

Common derives:

| Derive | Gives you |
|---|---|
| `Debug` | `{:?}` formatting |
| `Clone` | `.clone()` |
| `Copy` | Implicit copies (only if all fields are Copy) |
| `PartialEq`, `Eq` | `==` |
| `PartialOrd`, `Ord` | `<`, sorting |
| `Hash` | Use as `HashMap` key (with `Eq`) |
| `Default` | `Type::default()` with zero/empty fields |

Builder pattern for many optional fields:

```rust
#[derive(Default)]
struct Request { url: String, timeout_secs: u64, retries: u32 }

impl Request {
    fn new(url: &str) -> Self { Self { url: url.into(), timeout_secs: 30, ..Default::default() } }
    fn timeout(mut self, s: u64) -> Self { self.timeout_secs = s; self }
    fn retries(mut self, n: u32) -> Self { self.retries = n; self }
}

let req = Request::new("https://example.com").timeout(5).retries(3);
```

## Enums and Pattern Matching

Rust enums can hold data in each variant (they are "sum types" or tagged unions).

```rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    Color(u8, u8, u8),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x: 0, y: 0 } => println!("stay"),
        Command::Move { x, y } if x == y => println!("diagonal {x}"),   // match guard
        Command::Move { x, y } => println!("move to {x},{y}"),
        Command::Write(text) => println!("{text}"),
        Command::Color(r, ..) => println!("red = {r}"),                 // ignore the rest
    }
}
```

`match` must be exhaustive: adding a variant breaks every `match` that does not handle it, which is what you want.

Pattern syntax:

| Pattern | Matches |
|---|---|
| `5` | A literal |
| `1 \| 2` | Either |
| `1..=9`, `'a'..='z'` | Inclusive range |
| `_` | Anything, without binding |
| `x` | Anything, binds to `x` |
| `n @ 1..=9` | Binds and tests |
| `Some(x)`, `Ok(v)`, `Err(e)` | Enum variants |
| `(a, _, c)` | Tuples |
| `[first, .., last]`, `[x, rest @ ..]` | Slices |
| `Point { x, y: 0 }` | Struct fields |
| `&x`, `ref x`, `ref mut x` | References |
| `_ if cond` | Guard |

Shorter forms:

```rust
if let Some(user) = find_user(id) {
    println!("{}", user.name);
}

// let-else: bind or bail out
let Some(port) = parse_port(s) else {
    return Err("missing port".into());
};

// let chains (edition 2024, Rust 1.88+)
if let Some(cfg) = config
    && let Some(port) = cfg.port
    && port > 1024
{
    println!("using {port}");
}

while let Some(top) = stack.pop() {}

matches!(c, 'a'..='z' | 'A'..='Z');   // bool
```

Tested: [`src/enums.rs`](src/enums.rs).

## Option and Result

```rust
enum Option<T> { Some(T), None }        // a value or nothing (no null in Rust)
enum Result<T, E> { Ok(T), Err(E) }     // success or error
```

| Method | `Option<T>` | `Result<T, E>` |
|---|---|---|
| Get value or panic | `unwrap()`, `expect("msg")` | same |
| Value or default | `unwrap_or(v)`, `unwrap_or_default()`, `unwrap_or_else(f)` | same |
| Transform inner value | `map(f)` | `map(f)`, `map_err(f)` |
| Chain fallible steps | `and_then(f)` | `and_then(f)` |
| Fallback | `or(o)`, `or_else(f)` | `or_else(f)` |
| Convert | `ok_or(e)`, `ok_or_else(f)` -> Result | `ok()` -> Option, `err()` |
| Test | `is_some()`, `is_none()`, `is_some_and(f)` | `is_ok()`, `is_err()`, `is_ok_and(f)` |
| Filter | `filter(pred)` | |
| Borrow inside | `as_ref()`, `as_mut()`, `as_deref()` | `as_ref()`, `as_deref()` |
| Take out, leave None | `take()`, `replace(v)` | |
| Propagate | `?` (returns `None` early) | `?` (returns `Err` early, converting with `From`) |

```rust
let len = name.as_deref().map(str::len).unwrap_or(0);
let port: u16 = env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
```

## Error Handling

Two kinds of failure:

- **Recoverable**: return `Result<T, E>`. The caller decides.
- **Unrecoverable bugs**: `panic!`, `unreachable!`, `unwrap` on something that cannot fail. Panics unwind the thread (or abort, if configured).

The `?` operator returns early on `Err`, converting the error with `From::from`:

```rust
use std::fs;
use std::io;

fn read_number(path: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;       // io::Error -> Box<dyn Error>
    let n = text.trim().parse::<i64>()?;        // ParseIntError -> Box<dyn Error>
    Ok(n)
}
```

A custom error enum (library style):

```rust
use std::fmt;

#[derive(Debug)]
enum ConfigError {
    Missing(String),
    Io(std::io::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(k) => write!(f, "missing key: {k}"),
            ConfigError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self { ConfigError::Io(e) }   // lets `?` convert
}
```

Tested version with `source()`: [`src/errors.rs`](src/errors.rs).

### anyhow vs thiserror

| | [thiserror](https://crates.io/crates/thiserror) | [anyhow](https://crates.io/crates/anyhow) |
|---|---|---|
| For | Libraries | Applications (binaries) |
| What | Derive macro that writes `Display`, `Error` and `From` impls for your error enum | One easy error type, `anyhow::Result<T>`, with context |
| Callers can match on variants | Yes | Not easily (downcast) |

```rust
// thiserror
#[derive(Debug, thiserror::Error)]
enum DbError {
    #[error("user {0} not found")]
    NotFound(u64),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

// anyhow
use anyhow::{Context, Result};
fn load() -> Result<Config> {
    let text = std::fs::read_to_string("config.toml").context("reading config.toml")?;
    let cfg = toml::from_str(&text).context("parsing config.toml")?;
    Ok(cfg)
}
```

`main` can return a `Result`: `fn main() -> Result<(), Box<dyn std::error::Error>>` (or `anyhow::Result<()>`).

## Traits

Traits define shared behaviour, like interfaces.

```rust
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String { "shape".into() }   // default method
}

struct Circle { r: f64 }
impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.r * self.r }
}

// Static dispatch (generic, monomorphized, zero-cost)
fn describe(s: &impl Shape) -> String { format!("{}: {:.2}", s.name(), s.area()) }
fn describe2<S: Shape>(s: &S) -> String { describe(s) }

// Dynamic dispatch (trait object, vtable, one compiled function)
fn total(shapes: &[Box<dyn Shape>]) -> f64 { shapes.iter().map(|s| s.area()).sum() }

// Returning a trait
fn make() -> impl Shape { Circle { r: 1.0 } }        // one concrete type, hidden
fn make_any(big: bool) -> Box<dyn Shape> {            // different types at run time
    if big { Box::new(Circle { r: 10.0 }) } else { Box::new(Circle { r: 1.0 }) }
}
```

`impl Trait` vs `dyn Trait`:

| | `impl Trait` / generics | `dyn Trait` |
|---|---|---|
| Dispatch | Static (compile time) | Dynamic (vtable) |
| Speed | Inlinable, fastest | One pointer indirection |
| Binary size | One copy per concrete type | One copy |
| Mixed types in one collection | No | Yes (`Vec<Box<dyn Trait>>`) |
| Requirements | None | Trait must be dyn-compatible (no generic methods, no `Self` returns) |

Important standard traits:

| Trait | Purpose |
|---|---|
| `Debug`, `Display` | `{:?}` and `{}` formatting (`Display` also gives `.to_string()`) |
| `Clone`, `Copy` | Duplication |
| `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` | Comparison, sorting, hashing |
| `Default` | Default values |
| `From`, `Into`, `TryFrom`, `TryInto` | Conversions (implement `From`, get `Into` free) |
| `AsRef`, `AsMut`, `Borrow` | Cheap reference conversions |
| `Deref`, `DerefMut` | `*` operator and auto-deref (smart pointers) |
| `Drop` | Cleanup when a value goes out of scope |
| `Iterator`, `IntoIterator` | `for` loops and adapters |
| `Add`, `Sub`, `Mul`, `Index`, `Neg`... | Operator overloading (`std::ops`) |
| `Send`, `Sync` | Safe to move / share between threads (auto traits) |
| `Sized` | Size known at compile time (implicit bound) |
| `Error` | Error types (`source()`) |
| `FromStr` | `"..".parse::<T>()` |

Implement `Display` and `From`:

```rust
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self { Point { x, y } }
}
let p: Point = (1, 2).into();
```

Orphan rule: you can implement a trait for a type only if the trait or the type is defined in your crate. Wrap foreign types in a newtype (`struct Meters(f64);`) to get around it.

Tested: [`src/traits.rs`](src/traits.rs).

## Generics

```rust
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut it = items.iter();
    let mut best = it.next()?;
    for x in it {
        if x > best { best = x; }
    }
    Some(best)
}

// where clauses for long bounds
fn summarize<T, U>(t: &T, u: &U) -> String
where
    T: std::fmt::Display + Clone,
    U: std::fmt::Debug,
{
    format!("{t} {u:?}")
}

struct Stack<T> { items: Vec<T> }
impl<T> Stack<T> {
    fn push(&mut self, v: T) { self.items.push(v); }
}
impl Stack<String> {                   // methods only for Stack<String>
    fn total_len(&self) -> usize { self.items.iter().map(|s| s.len()).sum() }
}

// Associated types vs generic parameters
trait Container {
    type Item;                         // one Item type per implementation
    fn get(&self, i: usize) -> Option<&Self::Item>;
}

// Const generics
struct Matrix<const R: usize, const C: usize> { data: [[f64; C]; R] }

// Turbofish when inference needs help
let n = "5".parse::<u32>()?;
let v = (1..4).collect::<Vec<_>>();
```

## Iterators

Iterators are lazy: adapters build a pipeline that runs when consumed (`collect`, `sum`, `for`).

```rust
let v = vec![1, 2, 3, 4, 5];

v.iter()          // yields &T
v.iter_mut()      // yields &mut T
v.into_iter()     // yields T (consumes v)
```

| Adapter (lazy) | Does |
|---|---|
| `map(f)` | Transform each item |
| `filter(p)` | Keep items where `p` is true |
| `filter_map(f)` | Map to `Option`, keep the `Some`s |
| `flat_map(f)`, `flatten()` | Flatten nested iterators / Options |
| `enumerate()` | `(index, item)` |
| `zip(other)` | Pairs |
| `chain(other)` | One after another |
| `take(n)`, `skip(n)` | First n / all but first n |
| `take_while(p)`, `skip_while(p)` | While predicate holds |
| `step_by(n)` | Every nth |
| `rev()` | Reverse (double-ended iterators) |
| `peekable()` | Look ahead with `peek()` |
| `cloned()`, `copied()` | `&T` to `T` |
| `inspect(f)` | Debug side effects |
| `scan(state, f)` | Running state |
| `windows(n)`, `chunks(n)` | On slices: overlapping / non-overlapping groups |

| Consumer | Returns |
|---|---|
| `collect::<C>()` | Any collection: `Vec`, `HashMap`, `String`, `Result<Vec<_>, E>` |
| `sum()`, `product()` | Number |
| `count()` | usize |
| `min()`, `max()`, `min_by_key(f)`, `max_by(f)` | `Option<T>` |
| `fold(init, f)`, `reduce(f)` | Accumulated value |
| `any(p)`, `all(p)` | bool |
| `find(p)`, `position(p)` | `Option` |
| `last()`, `nth(n)` | `Option` |
| `partition(p)` | Two collections |
| `for_each(f)` | () |
| `unzip()` | Two collections from pairs |

```rust
let even_squares: Vec<u32> = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).collect();
let words: Vec<&str> = text.split_whitespace().collect();
let total: i32 = orders.iter().map(|o| o.amount).sum();
let by_id: HashMap<u64, &User> = users.iter().map(|u| (u.id, u)).collect();
let all_ok: Result<Vec<i32>, _> = ["1", "2"].iter().map(|s| s.parse::<i32>()).collect();
let joined = names.join(", ");
```

Custom iterator: implement `next`, get every adapter for free:

```rust
struct Countdown(u32);
impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 { None } else { self.0 -= 1; Some(self.0 + 1) }
    }
}
let v: Vec<u32> = Countdown(3).collect();   // [3, 2, 1]
```

Iterator chains compile to the same machine code as hand-written loops in optimized builds. Tested: [`src/iterators.rs`](src/iterators.rs).

## Collections

```rust
use std::collections::{HashMap, HashSet, BTreeMap, VecDeque, BinaryHeap};

// Vec
let mut v: Vec<i32> = Vec::with_capacity(10);
v.push(1); v.pop(); v.insert(0, 5); v.remove(0);
v.extend([1, 2, 3]);
v.sort(); v.sort_unstable(); v.sort_by_key(|x| -x); v.dedup();
v.retain(|&x| x > 1);
v.contains(&2); v.binary_search(&2);
v.get(10);              // Option, no panic
v[0];                   // panics if out of bounds
v.first(); v.last(); v.is_empty(); v.len();
v.drain(..2);           // remove a range, iterate it
v.truncate(1); v.clear();

// HashMap
let mut scores: HashMap<String, u32> = HashMap::new();
scores.insert("ada".into(), 10);
scores.get("ada");                                  // Option<&u32>
*scores.entry("bob".into()).or_insert(0) += 5;      // upsert
scores.entry("eve".into()).or_default();
scores.contains_key("ada");
scores.remove("ada");
for (name, score) in &scores {}

// HashSet
let a: HashSet<i32> = [1, 2, 3].into();
let b: HashSet<i32> = [2, 3, 4].into();
a.intersection(&b); a.union(&b); a.difference(&b);

// VecDeque (queue), BinaryHeap (max-heap; use Reverse for min-heap)
let mut q = VecDeque::new(); q.push_back(1); q.pop_front();
let mut h = BinaryHeap::new(); h.push(5); h.peek(); h.pop();
let mut min = BinaryHeap::new(); min.push(std::cmp::Reverse(5));
```

| Need | Use |
|---|---|
| Growable list | `Vec<T>` |
| Queue / deque | `VecDeque<T>` |
| Key-value, fast | `HashMap<K, V>` |
| Key-value, sorted keys | `BTreeMap<K, V>` |
| Unique values | `HashSet<T>` / `BTreeSet<T>` |
| Priority queue | `BinaryHeap<T>` |
| Fixed-size, on stack | `[T; N]` |

## Smart Pointers

| Type | Ownership | Mutation | Thread-safe | Use for |
|---|---|---|---|---|
| `Box<T>` | Single owner, heap | Through `&mut` | If `T` is | Recursive types, large values, trait objects |
| `Rc<T>` | Shared (reference counted) | No (immutable) | No | Shared ownership in one thread (graphs, trees) |
| `Arc<T>` | Shared, atomic counter | No (immutable) | Yes | Shared ownership across threads |
| `Cell<T>` | Inside another owner | Get/set copies | No | Small Copy values behind `&` |
| `RefCell<T>` | Inside another owner | Borrow checked at run time (panics on misuse) | No | Interior mutability, single thread |
| `Mutex<T>` / `RwLock<T>` | Inside another owner | Lock | Yes | Interior mutability across threads |
| `Weak<T>` | Non-owning | | Matches Rc/Arc | Break reference cycles (parent links) |
| `Cow<'a, T>` | Borrowed or owned | Clones on write | If `T` is | Avoid allocating when not needed |
| `OnceCell<T>` / `OnceLock<T>` / `LazyLock<T>` | Set once | Once | `OnceLock`, `LazyLock` yes | Lazy init, global config |

Common combinations: `Rc<RefCell<T>>` (shared mutable, one thread), `Arc<Mutex<T>>` (shared mutable, many threads), `Arc<RwLock<T>>` (read-heavy).

```rust
// Recursive type needs a Box
enum Expr { Num(i64), Add(Box<Expr>, Box<Expr>) }

// Global lazily-initialized value (std, Rust 1.80+)
use std::sync::LazyLock;
static CONFIG: LazyLock<Config> = LazyLock::new(|| load_config());
```

Tested: [`src/smart_pointers.rs`](src/smart_pointers.rs).

## Concurrency

Rust's ownership rules extend to threads: the `Send` and `Sync` traits make data races a compile error ("fearless concurrency").

```rust
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

// Spawn and join
let handle = thread::spawn(|| 2 + 2);
let four = handle.join().unwrap();

// Move data into a thread
let data = vec![1, 2, 3];
thread::spawn(move || println!("{data:?}")).join().unwrap();

// Shared state
let counter = Arc::new(Mutex::new(0));
let handles: Vec<_> = (0..4).map(|_| {
    let c = Arc::clone(&counter);
    thread::spawn(move || *c.lock().unwrap() += 1)
}).collect();
for h in handles { h.join().unwrap(); }

// Scoped threads (1.63): borrow local data, auto-joined
let mut nums = vec![1, 2, 3];
thread::scope(|s| {
    s.spawn(|| println!("{nums:?}"));
});
nums.push(4);

// Channels: multiple producers, single consumer
let (tx, rx) = mpsc::channel();
for id in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || tx.send(id).unwrap());
}
drop(tx);                        // close, or the receiving loop never ends
for msg in rx { println!("{msg}"); }
```

For data parallelism, the [rayon](https://crates.io/crates/rayon) crate turns `.iter()` into `.par_iter()`. Tested examples (Mutex, atomics, channels, scoped threads, RwLock): [`src/concurrency.rs`](src/concurrency.rs).

## Async Rust

`async fn` returns a future; nothing runs until it is `.await`ed by an executor. The standard library defines `Future` but ships no runtime; [Tokio](https://tokio.rs/) is the most widely used one.

```toml
# Cargo.toml
[dependencies]
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
```

```rust
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // run two futures concurrently
    let (a, b) = tokio::join!(fetch("https://example.com"), fetch("https://example.org"));

    // spawn a task
    let handle = tokio::spawn(async { 42 });
    let v = handle.await?;

    // timeout
    let res = tokio::time::timeout(Duration::from_secs(2), fetch("https://example.com")).await;

    // select the first to finish
    tokio::select! {
        _ = tokio::time::sleep(Duration::from_secs(1)) => println!("timer"),
        r = fetch("https://example.com") => println!("{r:?}"),
    }
    Ok(())
}

async fn fetch(url: &str) -> reqwest::Result<String> {
    reqwest::get(url).await?.text().await
}
```

Rules of thumb: never block inside async code (`std::thread::sleep`, heavy CPU loops, blocking file or DB calls); use `tokio::task::spawn_blocking` for those. Use `tokio::sync::Mutex` only when you must hold a lock across `.await`; otherwise `std::sync::Mutex` is fine and faster. Async closures (`async || {}`) are stable since Rust 1.85.

## Modules, Crates and Visibility

```
my_app/
├── Cargo.toml
├── src/
│   ├── main.rs          # binary crate root
│   ├── lib.rs           # library crate root (optional)
│   ├── config.rs        # mod config;
│   └── db/
│       ├── mod.rs       # mod db;  (or src/db.rs + src/db/ folder)
│       └── models.rs    # pub mod models; inside db
├── tests/               # integration tests (each file is a crate)
├── benches/
└── examples/            # cargo run --example name
```

```rust
// lib.rs
pub mod config;          // loads src/config.rs
mod internal;            // private module

pub use config::Config;  // re-export at the crate root

// visibility
pub fn api() {}          // public
pub(crate) fn helper() {} // visible in this crate only
pub(super) fn up() {}    // visible in the parent module
fn private() {}          // visible in this module and children

// paths
use crate::config::Config;   // from the crate root
use super::helper;           // parent module
use std::collections::{HashMap, HashSet};
use std::io::{self, Read};
```

## Testing and Documentation

```rust
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add(2, 2), 4);
        assert_ne!(add(2, 2), 5);
        assert!(add(1, 1) > 0, "custom message {}", 42);
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn panics() { divide(1, 0); }

    #[test]
    fn with_result() -> Result<(), String> {
        if add(1, 1) == 2 { Ok(()) } else { Err("math broke".into()) }
    }

    #[test]
    #[ignore = "slow"]
    fn slow_test() {}
}
```

Doc comments are tested too:

```rust
/// Adds two numbers.
///
/// ```
/// assert_eq!(my_crate::add(1, 2), 3);
/// ```
pub fn add(a: i32, b: i32) -> i32 { a + b }
```

| Command | Does |
|---|---|
| `cargo test` | Unit, integration and doc tests |
| `cargo test name_filter` | Tests whose name contains the filter |
| `cargo test -- --nocapture` | Show `println!` output |
| `cargo test -- --ignored` | Run ignored tests |
| `cargo test --doc` | Doc tests only |
| `cargo doc --open` | Build and open docs for your crate and dependencies |

Popular test tools: [cargo-nextest](https://nexte.st/) (faster runner), [proptest](https://crates.io/crates/proptest) (property testing), [insta](https://insta.rs/) (snapshot testing), [criterion](https://crates.io/crates/criterion) (benchmarks).

## Cargo Cheat Sheet

| Command | Purpose |
|---|---|
| `cargo new name` / `cargo init` | New project / in the current folder |
| `cargo build` / `cargo build --release` | Compile (target/debug, target/release) |
| `cargo run -- args` | Run, passing args to your program |
| `cargo check` | Type-check without producing a binary |
| `cargo add serde --features derive` | Add a dependency |
| `cargo add --dev pretty_assertions` | Dev dependency |
| `cargo remove serde` | Remove a dependency |
| `cargo update` | Update `Cargo.lock` within semver ranges |
| `cargo tree` | Dependency tree (`-d` shows duplicates) |
| `cargo fmt` / `cargo fmt --check` | Format |
| `cargo clippy -- -D warnings` | Lints, failing on warnings |
| `cargo fix` | Apply compiler suggestions |
| `cargo doc --open` | Documentation |
| `cargo bench` | Benchmarks |
| `cargo install ripgrep` | Install a binary from crates.io |
| `cargo publish` | Publish to crates.io |
| `cargo clean` | Delete `target/` |
| `cargo build --target x86_64-unknown-linux-musl` | Cross-compile (target installed via rustup) |
| `cargo metadata`, `cargo pkgid` | Machine-readable project info |

A typical `Cargo.toml`:

```toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2024"
rust-version = "1.88"          # minimum supported Rust version

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }

[dev-dependencies]
pretty_assertions = "1"

[features]
default = []
fast = []

[profile.release]
lto = true                     # smaller, faster binaries; slower builds
codegen-units = 1
strip = true
```

Version requirements: `"1.2"` means `^1.2` (>=1.2.0, <2.0.0); `"=1.2.3"` exact; `"~1.2"` >=1.2.0, <1.3.0. Commit `Cargo.lock` for applications (and, under current Cargo guidance, it is fine for libraries too).

Workspaces for multi-crate repos:

```toml
# Cargo.toml at the root
[workspace]
members = ["crates/*"]
resolver = "3"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
# in a member: serde = { workspace = true }
```

Useful cargo extensions: [cargo-watch](https://crates.io/crates/cargo-watch) / [bacon](https://dystroy.org/bacon/) (rebuild on save), [cargo-edit](https://crates.io/crates/cargo-edit) (`cargo upgrade`), [cargo-audit](https://crates.io/crates/cargo-audit) (security advisories), [cargo-deny](https://crates.io/crates/cargo-deny) (licenses and advisories), [cargo-expand](https://crates.io/crates/cargo-expand) (see macro output), [cargo-flamegraph](https://crates.io/crates/flamegraph) (profiling).

## Macros You Use Daily

| Macro | Does |
|---|---|
| `println!("{x} {y:?} {:.2}", f)` | Print with formatting (inline names since 1.58) |
| `eprintln!` | Print to stderr |
| `format!` | Build a `String` |
| `write!` / `writeln!` | Write to a `fmt::Write` or `io::Write` |
| `vec![1, 2, 3]`, `vec![0; n]` | Vec literal |
| `assert!`, `assert_eq!`, `assert_ne!`, `debug_assert!` | Assertions |
| `panic!`, `unreachable!`, `todo!`, `unimplemented!` | Abort the current thread |
| `dbg!(expr)` | Print file:line, expression and value; returns the value |
| `matches!(v, pattern)` | Pattern test as a bool |
| `include_str!("file.txt")`, `include_bytes!` | Embed files at compile time |
| `env!("CARGO_PKG_VERSION")` | Compile-time environment variable |
| `concat!`, `stringify!`, `line!`, `file!` | Compile-time helpers |
| `cfg!(target_os = "linux")` | Configuration test |

Format specifiers: `{}` Display, `{:?}` Debug, `{:#?}` pretty Debug, `{:>8}` right-align, `{:<8}` left, `{:^8}` center, `{:08.3}` zero-pad with 3 decimals, `{:x}` hex, `{:b}` binary, `{:e}` scientific, `{name}` inline variable, `{0} {0}` positional.

A small declarative macro:

```rust
macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = std::collections::HashMap::new();
        $(m.insert($k, $v);)*
        m
    }};
}
let m = hashmap! { "a" => 1, "b" => 2 };
```

## Common Compiler Errors and Fixes

| Code | Message (short) | Usual fix |
|---|---|---|
| E0382 | use of moved value | Borrow (`&x`) instead of moving, `.clone()`, or restructure |
| E0499 | cannot borrow as mutable more than once | Shorten borrows, split the struct, use indices |
| E0502 | cannot borrow as mutable because it is also borrowed as immutable | End the shared borrow before mutating (copy the value out) |
| E0505 | cannot move out because it is borrowed | Finish using the borrow first |
| E0506 | cannot assign because it is borrowed | Same |
| E0597 | borrowed value does not live long enough | Own the data or extend its scope |
| E0106 | missing lifetime specifier | Add `<'a>` or return an owned type |
| E0308 | mismatched types | Check `&` vs owned, `String` vs `&str`, `Option` wrapping |
| E0277 | trait bound not satisfied | Add a derive/impl or a bound (`T: Clone`) |
| E0599 | no method found | Import the trait (`use std::io::Read;`) or check the type |
| E0425 | cannot find value | Typo or missing `use` |
| E0433 | failed to resolve: use of undeclared crate or module | `cargo add` the crate or fix the path |
| E0373 | closure may outlive the current function | Add `move` |
| E0716 | temporary value dropped while borrowed | Bind the temporary to a `let` first |
| E0384 | cannot assign twice to immutable variable | Add `mut` |

Get a full explanation in the terminal: `rustc --explain E0502`.

## Popular Crates by Task

Picks are widely used, actively maintained crates; check [crates.io](https://crates.io/) and [lib.rs](https://lib.rs/) for alternatives.

| Task | Crate | Why it is the usual pick |
|---|---|---|
| Serialization | [serde](https://serde.rs/) + [serde_json](https://crates.io/crates/serde_json) | De facto standard; derive macros for any format |
| CLI arguments | [clap](https://crates.io/crates/clap) | Derive API, help text, completions |
| Async runtime | [tokio](https://tokio.rs/) | The ecosystem default |
| HTTP client | [reqwest](https://crates.io/crates/reqwest) | Simple async and blocking APIs |
| Web framework | [axum](https://crates.io/crates/axum) | Tokio team, tower middleware; [actix-web](https://actix.rs/) is the other big one |
| SQL | [sqlx](https://crates.io/crates/sqlx) (async, compile-time checked queries), [diesel](https://diesel.rs/) (ORM) | |
| Errors | [anyhow](https://crates.io/crates/anyhow), [thiserror](https://crates.io/crates/thiserror) | Apps vs libraries |
| Logging / tracing | [tracing](https://crates.io/crates/tracing) + tracing-subscriber | Structured, async-aware |
| Data parallelism | [rayon](https://crates.io/crates/rayon) | `par_iter()` |
| Random numbers | [rand](https://crates.io/crates/rand) | |
| Date and time | [chrono](https://crates.io/crates/chrono), [jiff](https://crates.io/crates/jiff) | |
| Regex | [regex](https://crates.io/crates/regex) | Linear-time matching |
| Config / env | [config](https://crates.io/crates/config), [dotenvy](https://crates.io/crates/dotenvy) | |
| Testing | [proptest](https://crates.io/crates/proptest), [insta](https://insta.rs/) | |
| Benchmarking | [criterion](https://crates.io/crates/criterion) | Statistics-driven |
| WebAssembly | [wasm-bindgen](https://crates.io/crates/wasm-bindgen) | JS interop |
| Python bindings | [PyO3](https://pyo3.rs/) | Write Python extensions in Rust |
| GUI / games | [egui](https://crates.io/crates/egui), [Bevy](https://bevy.org/) | |

## Rust vs Other Languages

| Concept | Rust | C++ | Go | Python / JS |
|---|---|---|---|---|
| Memory management | Ownership, no GC | Manual / RAII / smart pointers | Garbage collector | Garbage collector |
| Null | `Option<T>` | `nullptr`, `std::optional` | `nil` | `None` / `null` |
| Errors | `Result<T, E>` + `?` | Exceptions | `error` values | Exceptions |
| Polymorphism | Traits (static or `dyn`) | Templates, virtual | Interfaces | Duck typing |
| Data races | Compile error | Undefined behaviour | Race detector at run time | GIL / single thread |
| Package manager | Cargo (built in) | vcpkg, Conan, CMake | `go mod` | pip / npm |
| Compile speed | Slow-ish | Slow | Very fast | N/A |
| Learning curve | Steep at first | Steep | Gentle | Gentle |

## Editions and Recent Features

Editions are opt-in language versions set per crate (`edition = "2024"`); crates on different editions work together. Migrate with `cargo fix --edition`.

| Edition | Stabilized in | Notable changes |
|---|---|---|
| 2015 | 1.0 | Original |
| 2018 | 1.31 | Module path changes, `async`/`await` keywords reserved, NLL |
| 2021 | 1.56 | Disjoint closure captures, `IntoIterator` for arrays, resolver 2 |
| 2024 | 1.85 | `gen` keyword reserved, `unsafe extern` blocks, `#[unsafe(no_mangle)]`, RPIT lifetime capture rules, resolver 3 (MSRV-aware), let chains enabled from 1.88 |

Recent features worth knowing (stable Rust):

| Feature | Since |
|---|---|
| `let`-`else` | 1.65 |
| Generic associated types (GATs) | 1.65 |
| Scoped threads `thread::scope` | 1.63 |
| `OnceLock` | 1.70 |
| `async fn` and `impl Trait` in traits | 1.75 |
| `LazyCell`, `LazyLock` | 1.80 |
| Precise capturing `use<..>` | 1.82 |
| Async closures, edition 2024 | 1.85 |
| Trait upcasting (`&dyn Sub` to `&dyn Super`) | 1.86 |
| Let chains (edition 2024) | 1.88 |

## FAQ

**Is Rust hard to learn?**
The first few weeks are harder than most languages because of ownership and borrowing. After that, the compiler's strictness pays off: many bugs other languages find in production are compile errors in Rust. Read the compiler messages fully; they usually contain the fix.

**Should I use `clone()` to make the borrow checker happy?**
While learning, yes, freely. Cloning a small `String` costs nanoseconds. Optimize clones away later if profiling says they matter.

**When should I use `&str` vs `String` in a function signature?**
Take `&str` for read-only input. Take `String` when the function needs to store or own the string. Return `String` when you create a new string.

**What is the difference between `unwrap()` and `expect()`?**
Both panic on `None`/`Err`. `expect("reason")` adds your message, which makes crash reports readable. In application code prefer `?`; in tests and prototypes `unwrap` is fine.

**Is Rust faster than C++?**
They are in the same performance class; both compile to native code through LLVM (rustc uses LLVM by default). Real differences come from algorithms, allocations and data layout, not the language.

**Does Rust have a garbage collector?**
No. Memory is freed deterministically when the owner goes out of scope. `Rc`/`Arc` add reference counting where you opt in.

**Does Rust have classes and inheritance?**
No classes. Structs hold data, `impl` blocks add methods, traits share behaviour. Composition replaces inheritance.

**What does `unsafe` mean?**
It unlocks five operations the compiler cannot check (dereferencing raw pointers, calling unsafe functions, accessing mutable statics, implementing unsafe traits, accessing union fields). The borrow checker still runs. Keep unsafe blocks small and documented with `// SAFETY:` comments.

**Why is my compile slow?**
Use `cargo check` while editing, keep dependencies lean (`cargo tree`), split large crates into a workspace, and consider a faster linker (recent Rust versions use the LLD linker by default on some platforms such as x86_64 Linux). Release builds with `lto = true` are slower by design.

**Should I learn async right away?**
No. Learn ownership, traits and error handling with synchronous code first. Add Tokio when you build a network service.

**Can I use Rust for web development?**
Yes: backends with axum or actix-web, and front ends compiled to WebAssembly with frameworks such as [Leptos](https://leptos.dev/) or [Yew](https://yew.rs/).

**What is the difference between `Rc` and `Arc`?**
Both count references. `Arc` uses atomic operations so it can cross threads; `Rc` is cheaper but single-threaded. The compiler stops you from sending an `Rc` to another thread.

## Where to Go Next

1. Read [The Rust Programming Language](https://doc.rust-lang.org/book/) ("the Book"), free online. Chapters 4 (ownership), 10 (generics, traits, lifetimes) and 16 (concurrency) are the core.
2. Practice with [Rustlings](https://github.com/rust-lang/rustlings), small exercises that run in your terminal.
3. Browse [Rust by Example](https://doc.rust-lang.org/rust-by-example/) when you need a quick pattern.
4. Learn the standard library from [doc.rust-lang.org/std](https://doc.rust-lang.org/std/); the docs are excellent and searchable.
5. For async, read the [Tokio tutorial](https://tokio.rs/tokio/tutorial).
6. Write idiomatic code: run `cargo clippy` and read the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).
7. When you are ready for unsafe and low-level details: [The Rustonomicon](https://doc.rust-lang.org/nomicon/).
8. Build a project: a CLI with clap, then a web API with axum and sqlx.

## Contributing

PRs welcome. Keep entries accurate and version-aware (mark features with the Rust version that stabilized them). Code examples go in `src/` with tests; `cargo test` and `cargo clippy --all-targets -- -D warnings` must pass.

## License

MIT. See [LICENSE](LICENSE).

If this helped you, a star helps others find it.

## More free resources
Part of the [Ralpberry Labs](https://github.com/Ralpberry-Labs) open-source collection. See also [Top 100 Open Source](https://github.com/Ralpberry-Labs/top-100-oss).
