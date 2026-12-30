use std::{collections::HashSet, fs};

#[derive(Debug)]
pub enum Expression {
    Positive(i64),
    Negative(i64),
    IfPositive(i64, char, i64),
    IfNegative(i64, char, i64),
}

impl Expression {
    pub fn from(line: &str) -> Expression {
        let tokens: Vec<&str> = line.split_whitespace().skip(2).collect();
        match tokens[..] {
            ["acc", _, n] => Expression::Positive(n.parse::<i64>().unwrap_or(0)),
            [n, _, "acc"] => Expression::Negative(n.parse::<i64>().unwrap_or(0)),
            ["acc", _, n, "if", "acc", cmp, n_cmp] => Expression::IfPositive(
                n.parse::<i64>().unwrap_or(0),
                cmp.parse::<char>().unwrap_or('@'),
                n_cmp.parse::<i64>().unwrap_or(0),
            ),
            [n, _, "acc", "if", "acc", cmp, n_cmp] => Expression::IfNegative(
                n.parse::<i64>().unwrap_or(0),
                cmp.parse::<char>().unwrap_or('@'),
                n_cmp.parse::<i64>().unwrap_or(0),
            ),
            _ => panic!("Should not be here {:?}", tokens),
        }
    }
}

pub fn process(acc: i64, exp: &Expression) -> i64 {
    match *exp {
        Expression::Positive(n) => handle_positive(acc, n),
        Expression::Negative(n) => handle_negative(acc, n),
        Expression::IfPositive(n, cmp, n_cmp) => handle_if_positive(acc, n, cmp, n_cmp),
        Expression::IfNegative(n, cmp, n_cmp) => handle_if_negative(acc, n, cmp, n_cmp),
    }
}

pub fn handle_positive(acc: i64, num: i64) -> i64 {
    acc + num
}
pub fn handle_negative(acc: i64, num: i64) -> i64 {
    num - acc
}
pub fn handle_if_positive(acc: i64, num: i64, cmp: char, num_cmp: i64) -> i64 {
    if cmp == '>' {
        if acc > num_cmp { acc + num } else { acc }
    } else {
        if acc < num_cmp { acc + num } else { acc }
    }
}
pub fn handle_if_negative(acc: i64, num: i64, cmp: char, num_cmp: i64) -> i64 {
    if cmp == '>' {
        if acc > num_cmp { num - acc } else { acc }
    } else {
        if acc < num_cmp { num - acc } else { acc }
    }
}

fn main() {
    //let input = fs::read_to_string("input_small.txt").unwrap();
    let input = fs::read_to_string("input.txt").unwrap();

    let expressions: Vec<Expression> = input.lines().map(Expression::from).collect();

    let mut nums = HashSet::<i64>::new();

    for i in 1..100000 {
        let mut check = i;
        for exp in &expressions {
            check = process(check, exp);
        }
        if check == 2026 {
            nums.insert(i);
        }
    }

    println!("Final nums: {:?}", nums.len());
}
