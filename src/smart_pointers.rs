//! Box, Rc, RefCell, Weak, Cow.
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// Box makes recursive types possible (known size on the stack).
#[derive(Debug)]
pub enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

pub fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

/// Rc<RefCell<T>>: shared ownership + interior mutability (single thread).
#[derive(Debug)]
pub struct Node {
    pub name: String,
    pub children: RefCell<Vec<Rc<Node>>>,
    pub parent: RefCell<Weak<Node>>, // Weak avoids a reference cycle (leak)
}

pub fn node(name: &str) -> Rc<Node> {
    Rc::new(Node { name: name.into(), children: RefCell::new(vec![]), parent: RefCell::new(Weak::new()) })
}

pub fn add_child(parent: &Rc<Node>, child: &Rc<Node>) {
    *child.parent.borrow_mut() = Rc::downgrade(parent);
    parent.children.borrow_mut().push(Rc::clone(child));
}

/// Cow: borrow when possible, allocate only when the data must change.
pub fn normalize(input: &str) -> Cow<'_, str> {
    if input.contains('\t') {
        Cow::Owned(input.replace('\t', "    "))
    } else {
        Cow::Borrowed(input)
    }
}

/// RefCell for a cache behind a shared reference.
pub struct Memo {
    cache: RefCell<HashMap<u64, u64>>,
}

impl Memo {
    pub fn new() -> Self {
        Memo { cache: RefCell::new(HashMap::new()) }
    }
    pub fn fib(&self, n: u64) -> u64 {
        if n < 2 {
            return n;
        }
        if let Some(&v) = self.cache.borrow().get(&n) {
            return v;
        }
        let v = self.fib(n - 1) + self.fib(n - 2);
        self.cache.borrow_mut().insert(n, v);
        v
    }
}

impl Default for Memo {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes() {
        let e = Expr::Add(Box::new(Expr::Num(2)), Box::new(Expr::Mul(Box::new(Expr::Num(3)), Box::new(Expr::Num(4)))));
        assert_eq!(eval(&e), 14);
    }

    #[test]
    fn rc_tree() {
        let root = node("root");
        let leaf = node("leaf");
        add_child(&root, &leaf);
        assert_eq!(Rc::strong_count(&leaf), 2); // `leaf` + root's children
        assert_eq!(leaf.parent.borrow().upgrade().unwrap().name, "root");
        assert_eq!(Rc::weak_count(&root), 1);
    }

    #[test]
    fn cow_and_refcell() {
        assert!(matches!(normalize("plain"), Cow::Borrowed(_)));
        assert_eq!(normalize("a\tb"), "a    b");
        assert_eq!(Memo::new().fib(80), 23416728348467685);
    }
}
