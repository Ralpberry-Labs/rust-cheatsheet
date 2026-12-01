//! Lifetimes: when the compiler needs to know how long references live.

/// The result borrows from one of the inputs, so both share lifetime 'a.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// A struct holding a reference must name its lifetime.
pub struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Parser { input, pos: 0 }
    }

    /// Returns slices of the original input: no allocation.
    pub fn next_token(&mut self) -> Option<&'a str> {
        let rest = &self.input[self.pos..];
        let rest_trimmed = rest.trim_start();
        if rest_trimmed.is_empty() {
            return None;
        }
        let start = self.pos + (rest.len() - rest_trimmed.len());
        let len = rest_trimmed.find(char::is_whitespace).unwrap_or(rest_trimmed.len());
        self.pos = start + len;
        Some(&self.input[start..start + len])
    }
}

/// 'static: lives for the whole program (string literals).
pub fn greeting() -> &'static str {
    "hello"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifetimes() {
        let a = String::from("long string");
        let result;
        {
            let b = String::from("short");
            result = longest(&a, &b).to_string(); // owned copy outlives b
        }
        assert_eq!(result, "long string");

        let text = String::from("let x = 42");
        let mut p = Parser::new(&text);
        let tokens: Vec<&str> = std::iter::from_fn(|| p.next_token()).collect();
        assert_eq!(tokens, vec!["let", "x", "=", "42"]);
        assert_eq!(greeting(), "hello");
    }
}
