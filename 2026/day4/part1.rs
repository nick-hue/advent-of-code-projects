use std::fs;

fn main() {
    let input = fs::read_to_string("input_small.txt").unwrap();
    // let input = fs::read_to_string("input.txt").unwrap();

    for barcode in input.lines() {
        let ch: Vec<_> = barcode.as_bytes().iter().collect();
        println!("{:?}", ch);
    }
}
