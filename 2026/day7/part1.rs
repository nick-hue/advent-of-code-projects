use std::{collections::HashMap, fs};

#[derive(Debug)]
pub enum DirectionType {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
    Unknown,
}

fn parse_xy(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

impl DirectionType {
    pub fn from(input: &str) -> DirectionType {
        let words: Vec<&str> = input.split_whitespace().collect();
        match words.as_slice() {
            [dxy, "from", other] => {
                let (x, y) = parse_xy(dxy);
                DirectionType::From(x, y, other.to_string())
            }
            ["at", pos] => {
                let (x, y) = parse_xy(pos);
                DirectionType::At(x, y)
            }
            ["between", a, "and", b] => DirectionType::Between(a.to_string(), b.to_string()),
            _ => {
                panic!("should not be here: {input}");
            }
        }
    }
}

pub fn make_map_from(line: &str) -> (String, DirectionType) {
    let direction_input = line.split_once(" is ");

    let location_id: String = direction_input.unwrap().0.parse().unwrap();
    let rest: String = direction_input.unwrap().1.parse().unwrap();

    let dir_type = DirectionType::from(&rest);

    (location_id, dir_type)
}

// recurse back when having fount an at input

fn main() {
    let input = fs::read_to_string("input_small.txt").unwrap();
    // let input = fs::read_to_string("input.txt").unwrap();

    let mut locations = HashMap::<String, Vec<DirectionType>>::new();

    for line in input.lines() {
        let (id, dir) = make_map_from(line);
        locations.entry(id).or_default().push(dir);
    }

    for (k, v) in locations {
        println!("{k} -> {:?}", v);
    }

    let word = "SHOVEL";
    for (id, dirs) in &locations {
        for dir in dirs {
            match dir {
                DirectionType::At(x, y) => handle_at(id, *x, *y),
                DirectionType::From(dx, dy, other) => handle_from(id, *dx, *dy, other),
                DirectionType::Between(a, b) => handle_between(id, a, b),
                DirectionType::Unknown => {}
            }
        }
    }
}

pub fn handle_at(id: &str, x: i64, y: i64) {}

pub fn handle_from(id: &str, dx: i64, dy: i64, other: &str) {}

pub fn handle_between(id: &str, a: &str, b: &str) {}
