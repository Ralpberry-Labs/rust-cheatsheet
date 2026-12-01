//! Iterators: adapters, collect, custom iterators.
use std::collections::HashMap;

pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for w in text.split_whitespace().map(|w| w.to_lowercase()) {
        *counts.entry(w).or_insert(0) += 1;
    }
    counts
}

pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut v: Vec<_> = word_counts(text).into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

pub fn even_squares(limit: u32) -> Vec<u32> {
    (1..=limit).filter(|n| n % 2 == 0).map(|n| n * n).collect()
}

/// A custom iterator: implement `next` and get every adapter for free.
pub struct Fibonacci {
    a: u64,
    b: u64,
}

pub fn fibonacci() -> Fibonacci {
    Fibonacci { a: 0, b: 1 }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        let out = self.a;
        let next = self.a.checked_add(self.b)?; // stop instead of overflowing
        self.a = self.b;
        self.b = next;
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapters() {
        assert_eq!(even_squares(6), vec![4, 16, 36]);
        assert_eq!(top_words("a b a c b a", 2), vec![("a".into(), 3), ("b".into(), 2)]);
        let v = vec![1, 2, 3, 4, 5];
        assert_eq!(v.iter().sum::<i32>(), 15);
        assert_eq!(v.iter().rev().take(2).copied().collect::<Vec<_>>(), vec![5, 4]);
        assert_eq!(v.iter().position(|&x| x == 3), Some(2));
        assert!(v.iter().any(|&x| x > 4));
        assert!(v.iter().all(|&x| x > 0));
        assert_eq!(v.iter().fold(0, |acc, x| acc + x * x), 55);
        assert_eq!(v.chunks(2).map(|c| c.len()).collect::<Vec<_>>(), vec![2, 2, 1]);
        assert_eq!(v.windows(2).filter(|w| w[0] < w[1]).count(), 4);
        let (even, odd): (Vec<i32>, Vec<i32>) = v.iter().partition(|&&x| x % 2 == 0);
        assert_eq!((even, odd), (vec![2, 4], vec![1, 3, 5]));
        let zipped: Vec<(i32, char)> = v.iter().copied().zip("abc".chars()).collect();
        assert_eq!(zipped, vec![(1, 'a'), (2, 'b'), (3, 'c')]);
        let joined = ["a", "b"].iter().enumerate().map(|(i, s)| format!("{i}{s}")).collect::<Vec<_>>().join(",");
        assert_eq!(joined, "0a,1b");
        let nested = vec![vec![1], vec![2, 3]];
        assert_eq!(nested.into_iter().flatten().collect::<Vec<_>>(), vec![1, 2, 3]);
        let parsed: Result<Vec<i32>, _> = ["1", "2", "x"].iter().map(|s| s.parse::<i32>()).collect();
        assert!(parsed.is_err());
        assert_eq!(v.iter().max_by_key(|&&x| (x as i32 - 3).abs()), Some(&5));
    }

    #[test]
    fn custom_iterator() {
        let first: Vec<u64> = fibonacci().take(8).collect();
        assert_eq!(first, vec![0, 1, 1, 2, 3, 5, 8, 13]);
        assert_eq!(fibonacci().skip_while(|&x| x < 100).next(), Some(144));
        assert!(fibonacci().count() > 90); // ends before u64 overflow
    }
}
