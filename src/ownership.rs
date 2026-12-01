//! Ownership, moves, borrowing and slices.

/// Takes ownership: the caller's String is moved in and dropped at the end.
pub fn consume(s: String) -> usize {
    s.len()
}

/// Borrows immutably: the caller keeps ownership.
pub fn length(s: &str) -> usize {
    s.len()
}

/// Borrows mutably: can change the caller's value.
pub fn shout(s: &mut String) {
    s.make_ascii_uppercase();
    s.push('!');
}

/// Returns a slice borrowed from the input (lifetime elided).
pub fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

/// Sum without taking ownership of the Vec.
pub fn sum(values: &[i64]) -> i64 {
    values.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_borrow_and_clone() {
        let s = String::from("hello");
        assert_eq!(length(&s), 5); // borrow
        let t = s.clone(); // deep copy
        assert_eq!(consume(s), 5); // move: `s` is unusable after this line
        assert_eq!(t, "hello");

        let mut m = String::from("hi");
        shout(&mut m);
        assert_eq!(m, "HI!");

        assert_eq!(first_word("hello world"), "hello");
        let v = vec![1, 2, 3];
        assert_eq!(sum(&v), 6);
        assert_eq!(sum(&v[1..]), 5); // slice of a Vec
        assert_eq!(v.len(), 3); // still owned here
    }

    #[test]
    fn copy_types_are_copied() {
        let a = 5;
        let b = a; // i32 is Copy: both remain usable
        assert_eq!(a + b, 10);
    }
}
