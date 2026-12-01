//! Enums, pattern matching, Option and a small state machine.

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    Color(u8, u8, u8),
}

pub fn parse_command(input: &str) -> Option<Command> {
    let mut parts = input.split_whitespace();
    match parts.next()? {
        "quit" => Some(Command::Quit),
        "move" => {
            let x = parts.next()?.parse().ok()?;
            let y = parts.next()?.parse().ok()?;
            Some(Command::Move { x, y })
        }
        "write" => {
            let rest: Vec<&str> = parts.collect();
            if rest.is_empty() { None } else { Some(Command::Write(rest.join(" "))) }
        }
        _ => None,
    }
}

pub fn describe(cmd: &Command) -> String {
    match cmd {
        Command::Quit => "quit".to_string(),
        Command::Move { x: 0, y: 0 } => "stay".to_string(),
        Command::Move { x, y } if *x == *y => format!("diagonal {x}"),
        Command::Move { x, y } => format!("move to {x},{y}"),
        Command::Write(text) => format!("write {} chars", text.len()),
        Command::Color(r, _, _) if *r > 200 => "reddish".to_string(),
        Command::Color(..) => "color".to_string(),
    }
}

pub fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        1..=3 => "small",
        4..=99 => "medium",
        _ => "large",
    }
}

/// A state machine where invalid transitions return None.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    Open,
    Closed,
    Locked,
}

impl Door {
    pub fn next(self, action: &str) -> Option<Door> {
        use Door::*;
        match (self, action) {
            (Open, "close") => Some(Closed),
            (Closed, "open") => Some(Open),
            (Closed, "lock") => Some(Locked),
            (Locked, "unlock") => Some(Closed),
            _ => None,
        }
    }
}

/// if let / let-else / let chains (edition 2024, Rust 1.88+)
pub fn port_from(s: &str) -> Result<u16, String> {
    let Some((_, port)) = s.rsplit_once(':') else {
        return Err(format!("no port in {s:?}"));
    };
    if let Ok(p) = port.parse::<u16>()
        && p != 0
    {
        Ok(p)
    } else {
        Err(format!("bad port {port:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_match() {
        assert_eq!(parse_command("move 3 3"), Some(Command::Move { x: 3, y: 3 }));
        assert_eq!(parse_command("move x 3"), None);
        assert_eq!(parse_command("write hello there"), Some(Command::Write("hello there".into())));
        assert_eq!(describe(&Command::Move { x: 3, y: 3 }), "diagonal 3");
        assert_eq!(describe(&Command::Move { x: 0, y: 0 }), "stay");
        assert_eq!(describe(&Command::Color(255, 0, 0)), "reddish");
        assert_eq!(classify(-5), "negative");
        assert_eq!(classify(2), "small");
        assert_eq!(classify(1000), "large");
    }

    #[test]
    fn state_machine() {
        let d = Door::Open.next("close").and_then(|d| d.next("lock"));
        assert_eq!(d, Some(Door::Locked));
        assert_eq!(Door::Locked.next("open"), None);
    }

    #[test]
    fn option_helpers() {
        assert_eq!(port_from("localhost:8080"), Ok(8080));
        assert!(port_from("localhost:0").is_err());
        assert_eq!(port_from("localhost"), Err("no port in \"localhost\"".to_string()));
        let name: Option<&str> = None;
        assert_eq!(name.unwrap_or("anon"), "anon");
        assert_eq!(Some(3).map(|x| x * 2).filter(|x| *x > 5), Some(6));
        assert_eq!(Some(4).ok_or("missing"), Ok(4));
    }
}
