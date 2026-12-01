//! Traits, generics, trait objects and operator overloading.
use std::fmt;
use std::ops::Add;

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String {
        // default method
        "shape".to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub r: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub w: f64,
    pub h: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
    fn name(&self) -> String {
        "circle".into()
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

/// Static dispatch: monomorphized per type.
pub fn describe(shape: &impl Shape) -> String {
    format!("{} with area {:.1}", shape.name(), shape.area())
}

/// Dynamic dispatch: one function, a vtable at run time.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// Generic with trait bounds and a where clause.
pub fn largest<T>(items: &[T]) -> Option<&T>
where
    T: PartialOrd,
{
    let mut it = items.iter();
    let mut best = it.next()?;
    for x in it {
        if x > best {
            best = x;
        }
    }
    Some(best)
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point { x, y }
    }
}

/// A trait with an associated type, like Iterator.
pub trait Container {
    type Item;
    fn get(&self, i: usize) -> Option<&Self::Item>;
    fn first(&self) -> Option<&Self::Item> {
        self.get(0)
    }
}

pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }
    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Container for Stack<T> {
    type Item = T;
    fn get(&self, i: usize) -> Option<&T> {
        self.items.get(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traits_and_generics() {
        assert_eq!(describe(&Rect { w: 2.0, h: 3.0 }), "shape with area 6.0");
        assert_eq!(describe(&Circle { r: 1.0 }), "circle with area 3.1");
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Rect { w: 1.0, h: 2.0 }), Box::new(Rect { w: 3.0, h: 1.0 })];
        assert_eq!(total_area(&shapes), 5.0);
        assert_eq!(largest(&[3, 9, 2]), Some(&9));
        assert_eq!(largest::<i32>(&[]), None);
        assert_eq!(largest(&["b", "a"]), Some(&"b"));
    }

    #[test]
    fn operators_display_from() {
        let p = Point { x: 1, y: 2 } + Point::from((3, 4));
        assert_eq!(p, Point { x: 4, y: 6 });
        assert_eq!(p.to_string(), "(4, 6)");
        let q: Point = (5, 5).into();
        assert_eq!(format!("{q:?}"), "Point { x: 5, y: 5 }");
        assert_eq!(Point::default(), Point { x: 0, y: 0 });
    }

    #[test]
    fn associated_types() {
        let mut s = Stack::new();
        s.push("a");
        s.push("b");
        assert_eq!(s.first(), Some(&"a"));
        assert_eq!(s.pop(), Some("b"));
        assert_eq!(s.len(), 1);
    }
}
