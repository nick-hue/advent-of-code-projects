
use std::fs;

fn main() {
    let input = fs::read_to_string("input_small.txt").unwrap();
    // let input = fs::read_to_string("input.txt").unwrap();

    for line in input.lines() {
        println!("{line}");
    }
}

