use std::{collections::HashMap, fs};

#[derive(Debug)]
pub enum DirectionType {
    At(String, i64, i64),
    From(String, i64, i64, String),
    Between(String, String, String),
}

fn parse_xy(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

impl DirectionType {
    pub fn from(input: &str) -> DirectionType {
        let words: Vec<&str> = input.split_whitespace().collect();
        //println!("{:?}", words);
        match words.as_slice() {
            [origin, "is", dxy, "from", other] => {
                let (x, y) = parse_xy(dxy);
                DirectionType::From(origin.to_string(), x, y, other.to_string())
            }
            [origin, "is", "at", pos] => {
                let (x, y) = parse_xy(pos);
                DirectionType::At(origin.to_string(), x, y)
            }
            [origin, "is", "between", a, "and", b] => {
                DirectionType::Between(origin.to_string(), a.to_string(), b.to_string())
            }
            _ => {
                panic!("should not be here: {input}");
            }
        }
    }
}

pub fn handle_from(origin_pos: (i64, i64), other_pos: (i64, i64)) -> Option<(i64, i64)> {
    Some((origin_pos.0 + other_pos.0, origin_pos.1 + other_pos.1))
}
pub fn handle_between(origin_pos: (i64, i64), other_pos: (i64, i64)) -> Option<(i64, i64)> {
    Some((
        (origin_pos.0 + other_pos.0) / 2,
        (origin_pos.1 + other_pos.1) / 2,
    ))
}

pub fn process(
    name: &str,
    dirs: &[DirectionType],
    found: &mut HashMap<String, (i64, i64)>,
) -> Option<(i64, i64)> {
    if let Some(&pos) = found.get(name) {
        return Some(pos);
    }

    for dir in dirs {
        let pos = match dir {
            DirectionType::At(n, x, y) if n == name => Some((*x, *y)),
            DirectionType::From(n, x, y, other_n) if n == name => {
                if let Some(other_pos) = process(other_n, dirs, found) {
                    handle_from((*x, *y), other_pos)
                } else {
                    None
                }
            }
            DirectionType::Between(n, name_a, name_b) if n == name => {
                let pos_a = process(name_a, dirs, found);
                let pos_b = process(name_b, dirs, found);
                if let (Some(a), Some(b)) = (pos_a, pos_b) {
                    handle_between(a, b)
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(pos) = pos {
            found.insert(name.to_string(), pos);
            return Some(pos);
        }
    }

    None
}

fn main() {
    //let input = fs::read_to_string("input_small.txt").unwrap();
    let input = fs::read_to_string("input.txt").unwrap();

    let start = "SHOVEL";

    let directions: Vec<DirectionType> = input.lines().map(DirectionType::from).collect();
    let mut found = HashMap::new();
    let result = process(start, &directions, &mut found);

    println!("Result pos for shovel : {:?}", result);
}
