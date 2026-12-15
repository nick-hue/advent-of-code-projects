use std::{collections::HashSet, fs};

#[derive(Debug)]
pub enum Button {
    Ins(u64),             // [A]
    Mult(u64),            // [*A]
    Div(u64),             // [/A]
    Repl(String, String), // [A->B]
    Oct,                  // go from decimal to octal
    Bksp,                 // remove right most char, if 0 stay 0
}

pub fn get_buttons(input: String) -> Vec<Button> {
    input.split_ascii_whitespace().map(parse_button).collect()
}

pub fn parse_button(word: &str) -> Button {
    let inner = word.trim_start_matches('[').trim_end_matches(']');
    if let Some((a, b)) = inner.split_once("->") {
        Button::Repl(a.to_string(), b.to_string())
    } else if let Some(n) = inner.strip_prefix('*') {
        Button::Mult(n.parse().unwrap())
    } else if let Some(n) = inner.strip_prefix('/') {
        Button::Div(n.parse().unwrap())
    } else if inner == "oct" {
        Button::Oct
    } else if inner == "bksp" {
        Button::Bksp
    } else {
        Button::Ins(inner.parse().unwrap())
    }
}

pub fn press(value: u64, button: &Button) -> u64 {
    match button {
        Button::Ins(a) => insert(value, *a),
        Button::Mult(a) => multiply(value, *a),
        Button::Div(a) => divide(value, *a),
        Button::Repl(a, b) => replace(value, a, b),
        Button::Oct => octal(value),
        Button::Bksp => backspace(value),
    }
}

pub fn insert(value: u64, number: u64) -> u64 {
    (value.to_string() + &number.to_string()).parse().unwrap()
}

pub fn multiply(value: u64, number: u64) -> u64 {
    value * number
}

pub fn divide(value: u64, number: u64) -> u64 {
    value / number
}

pub fn replace(value: u64, a: &str, b: &str) -> u64 {
    value.to_string().replace(a, b).parse().unwrap()
}

pub fn octal(value: u64) -> u64 {
    let s = format!("{:o}", value);
    s.parse().unwrap()
}

pub fn backspace(value: u64) -> u64 {
    if value < 10 {
        return 0;
    }
    let mut s = value.to_string();
    s.pop();
    s.parse().unwrap_or(0)
}

pub fn press_recurse(value: u64, buttons: &[Button], seen: &mut HashSet<u64>) -> () {
    if !seen.insert(value) {
        return;
    }

    for button in buttons {
        let next = press(value, button);
        if next.to_string().trim_start_matches('-').len() <= 4 {
            press_recurse(next, buttons, seen);
        }
    }
}

fn main() {
    //let input = fs::read_to_string("input_small.txt").unwrap();
    let input = fs::read_to_string("input.txt").unwrap();

    let buttons = get_buttons(input);

    println!("{:?}", buttons);

    let mut seen: HashSet<u64> = HashSet::new();

    press_recurse(0, &buttons, &mut seen);
    let total: u64 = seen.iter().sum();

    println!("Sum is {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert() {
        assert_eq!(insert(12, 3), 123);
        assert_eq!(insert(0, 9), 9); // "09" parses as 9
    }

    #[test]
    fn test_multiply() {
        assert_eq!(multiply(12, 9), 108);
        assert_eq!(multiply(0, 9), 0);
    }

    #[test]
    fn test_divide() {
        assert_eq!(divide(9, 3), 3);
        assert_eq!(divide(9, 2), 4); // integer division rounds down
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace(121, "1", "9"), 929); // every match, not just the first
        assert_eq!(replace(0, "0", "5"), 5);
        assert_eq!(replace(234, "1", "9"), 234); // no match: unchanged
    }

    #[test]
    fn test_octal() {
        assert_eq!(octal(0), 0);
        assert_eq!(octal(7), 7);
        assert_eq!(octal(8), 10);
        assert_eq!(octal(64), 100);
    }

    #[test]
    fn test_backspace() {
        assert_eq!(backspace(0), 0);
        assert_eq!(backspace(123), 12);
        assert_eq!(backspace(5), 0); // only digit removed: back to 0
    }

    #[test]
    fn test_parse_button() {
        assert!(matches!(parse_button("[9]"), Button::Ins(9)));
        assert!(matches!(parse_button("[*9]"), Button::Mult(9)));
        assert!(matches!(parse_button("[/2]"), Button::Div(2)));
        assert!(matches!(parse_button("[oct]"), Button::Oct));
        assert!(matches!(parse_button("[bksp]"), Button::Bksp));
        match parse_button("[1->9]") {
            Button::Repl(a, b) => assert_eq!((a.as_str(), b.as_str()), ("1", "9")),
            other => panic!("expected Repl, got {other:?}"),
        }
    }

    #[test]
    fn test_press_sequence() {
        // 0 -[9]-> 9 -[*9]-> 81 -[oct]-> 121
        let buttons = get_buttons("[9] [*9] [oct]".to_string());
        let v = buttons.iter().fold(0, press);
        assert_eq!(v, 121);
    }
}
