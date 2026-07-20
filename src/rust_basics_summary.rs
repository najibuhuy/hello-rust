//! # Rust Dasar — Ringkasan / Summary
//!
//! Concepts summarized from the YouTube course
//! "Tutorial Rust Dasar (Bahasa Indonesia)" by Programmer Zaman Now.
//! <https://youtu.be/FkASrE05VY4>
//!
//! `src/main.rs` already covers the earliest chapters (variables, mutability,
//! shadowing, scalar types, tuples, arrays). This module continues from there
//! into the core language features and demonstrates each with a unit test.
//!
//! Idiomatic-testing note: instead of only `println!`, each concept is written
//! as a small function that RETURNS a value, and the test ASSERTS on it with
//! `assert_eq!` / `assert!`. That way the test actually fails if the behavior
//! is wrong — a `println!`-only test always "passes".
//!
//! Run everything in this module with:
//!     cargo test rust_basics_summary

#![allow(dead_code)] // These are teaching examples, not all are called from main.

// ---------------------------------------------------------------------------
// 1. Functions & return values
//    The last expression (no semicolon) is the return value.
// ---------------------------------------------------------------------------
fn add(a: i32, b: i32) -> i32 {
    a + b // no semicolon => this is returned
}

// ---------------------------------------------------------------------------
// 2. Control flow — `if` is an expression (it produces a value)
// ---------------------------------------------------------------------------
fn categorize(n: i32) -> &'static str {
    if n > 0 {
        "positive"
    } else if n < 0 {
        "negative"
    } else {
        "zero"
    }
}

// ---------------------------------------------------------------------------
// 3. `match` — exhaustive pattern matching
// ---------------------------------------------------------------------------
fn day_name(day: u8) -> &'static str {
    match day {
        1 => "Monday",
        2..=5 => "weekday",   // inclusive range pattern
        6 | 7 => "weekend",   // multiple patterns with |
        _ => "invalid",       // catch-all is required for exhaustiveness
    }
}

// ---------------------------------------------------------------------------
// 4. Loops — `loop` can return a value via `break`; `for` iterates ranges.
// ---------------------------------------------------------------------------
fn first_power_of_two_over(limit: u32) -> u32 {
    let mut value = 1;
    loop {
        if value > limit {
            break value; // break carries the value out of the loop
        }
        value *= 2;
    }
}

fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

// ---------------------------------------------------------------------------
// 5. Ownership & move — a String is moved, not copied.
// ---------------------------------------------------------------------------
fn take_ownership(s: String) -> usize {
    s.len() // `s` is dropped when this function ends
}

// ---------------------------------------------------------------------------
// 6. References & borrowing — pass a reference to avoid moving/copying.
//    &mut allows mutation without taking ownership.
// ---------------------------------------------------------------------------
fn char_count(s: &str) -> usize {
    s.chars().count()
}

fn push_exclamation(s: &mut String) {
    s.push('!');
}

// ---------------------------------------------------------------------------
// 7. Slices — a borrowed view into part of a collection.
// ---------------------------------------------------------------------------
fn first_word(sentence: &str) -> &str {
    match sentence.find(' ') {
        Some(idx) => &sentence[..idx],
        None => sentence,
    }
}

// ---------------------------------------------------------------------------
// 8. Structs, methods (&self), and associated functions (::new)
// ---------------------------------------------------------------------------
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Associated function (no self) — a constructor by convention.
    fn new(width: u32, height: u32) -> Self {
        Rectangle { width, height }
    }

    // Method — borrows self.
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn is_square(&self) -> bool {
        self.width == self.height
    }
}

// ---------------------------------------------------------------------------
// 9. Enums & pattern matching over variants (with data)
// ---------------------------------------------------------------------------
enum Shape {
    Circle(f64),           // radius
    Rectangle(f64, f64),   // width, height
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
        }
    }
}

// ---------------------------------------------------------------------------
// 10. Option<T> — the idiomatic "maybe a value" type (no null in Rust).
// ---------------------------------------------------------------------------
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

// ---------------------------------------------------------------------------
// 11. Result<T, E> & the `?` operator — recoverable error handling.
// ---------------------------------------------------------------------------
fn parse_and_double(text: &str) -> Result<i32, std::num::ParseIntError> {
    let n: i32 = text.parse()?; // `?` returns early on Err
    Ok(n * 2)
}

// ---------------------------------------------------------------------------
// 12. Vec<T> — a growable array on the heap.
// ---------------------------------------------------------------------------
fn even_numbers(up_to: i32) -> Vec<i32> {
    let mut result = Vec::new();
    for n in 0..up_to {
        if n % 2 == 0 {
            result.push(n);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 13. HashMap<K, V> — key/value store.
// ---------------------------------------------------------------------------
use std::collections::HashMap;

fn word_lengths(words: &[&str]) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for &word in words {
        map.insert(word.to_string(), word.len());
    }
    map
}

// ---------------------------------------------------------------------------
// 14. Generics + traits — write code that works for many types.
// ---------------------------------------------------------------------------
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut max = items[0];
    for &item in items {
        if item > max {
            max = item;
        }
    }
    max
}

trait Greet {
    fn greet(&self) -> String;
}

struct Person {
    name: String,
}

impl Greet for Person {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name)
    }
}

// ---------------------------------------------------------------------------
// 15. Closures & iterators — functional-style data processing.
// ---------------------------------------------------------------------------
fn sum_of_squares(numbers: &[i32]) -> i32 {
    numbers.iter().map(|x| x * x).sum()
}

// ===========================================================================
// Unit tests — one per concept above.
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_categorize() {
        assert_eq!(categorize(10), "positive");
        assert_eq!(categorize(-4), "negative");
        assert_eq!(categorize(0), "zero");
    }

    #[test]
    fn test_day_name() {
        assert_eq!(day_name(1), "Monday");
        assert_eq!(day_name(3), "weekday");
        assert_eq!(day_name(7), "weekend");
        assert_eq!(day_name(99), "invalid");
    }

    #[test]
    fn test_loop_break_value() {
        assert_eq!(first_power_of_two_over(10), 16);
    }

    #[test]
    fn test_for_loop() {
        assert_eq!(sum_to(5), 15); // 1+2+3+4+5
    }

    #[test]
    fn test_ownership() {
        let s = String::from("hello");
        assert_eq!(take_ownership(s), 5);
        // NOTE: `s` cannot be used here anymore — it was moved into the function.
    }

    #[test]
    fn test_borrowing() {
        let s = String::from("héllo"); // 5 chars, but 6 bytes (é is 2 bytes)
        assert_eq!(char_count(&s), 5);
        assert_eq!(s.len(), 6); // s is still usable — we only borrowed it
    }

    #[test]
    fn test_mutable_borrow() {
        let mut s = String::from("hi");
        push_exclamation(&mut s);
        assert_eq!(s, "hi!");
    }

    #[test]
    fn test_slice() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
    }

    #[test]
    fn test_struct_methods() {
        let rect = Rectangle::new(4, 3);
        assert_eq!(rect.area(), 12);
        assert!(!rect.is_square());

        let sq = Rectangle::new(5, 5);
        assert!(sq.is_square());
    }

    #[test]
    fn test_enum() {
        let c = Shape::Circle(2.0);
        assert!((c.area() - 12.566).abs() < 0.01); // compare floats with a tolerance

        let r = Shape::Rectangle(3.0, 4.0);
        assert_eq!(r.area(), 12.0);
    }

    #[test]
    fn test_option() {
        assert_eq!(safe_divide(10.0, 2.0), Some(5.0));
        assert_eq!(safe_divide(1.0, 0.0), None);
    }

    #[test]
    fn test_result_ok() {
        assert_eq!(parse_and_double("21"), Ok(42));
    }

    #[test]
    fn test_result_err() {
        assert!(parse_and_double("not a number").is_err());
    }

    #[test]
    fn test_vec() {
        assert_eq!(even_numbers(10), vec![0, 2, 4, 6, 8]);
    }

    #[test]
    fn test_hashmap() {
        let map = word_lengths(&["cat", "hello"]);
        assert_eq!(map.get("cat"), Some(&3));
        assert_eq!(map.get("hello"), Some(&5));
        assert_eq!(map.get("missing"), None);
    }

    #[test]
    fn test_generics() {
        assert_eq!(largest(&[3, 7, 2, 9, 4]), 9);
        assert_eq!(largest(&['a', 'z', 'm']), 'z');
    }

    #[test]
    fn test_trait() {
        let p = Person {
            name: String::from("Najib"),
        };
        assert_eq!(p.greet(), "Hello, Najib!");
    }

    #[test]
    fn test_closures_and_iterators() {
        assert_eq!(sum_of_squares(&[1, 2, 3]), 14); // 1 + 4 + 9
    }
}
