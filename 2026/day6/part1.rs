use core::num;
use std::{collections::HashMap, fs};

pub fn trace(
    num_id: u64,
    input_map: &HashMap<u64, Vec<u64>>,
    seen: &mut Vec<u64>,
    count_map: &mut HashMap<u64, u64>,
    count: u64,
) {
    // id will be from input_map the next one
    if seen.contains(&num_id) {
        return;
    }
    seen.push(num_id);

    for next_one in input_map.get(&num_id).map(|v| v.as_slice()).unwrap_or(&[]) {
        trace(*next_one, input_map, seen, count_map, count + 1);
    }
}

fn main() {
    let input = fs::read_to_string("input_small.txt").unwrap();
    // let input = fs::read_to_string("input.txt").unwrap();

    let mut input_map = HashMap::<u64, Vec<u64>>::new();

    for line in input.lines() {
        let vars = line.split_once('-');

        let start: u64 = vars.unwrap().0.parse().unwrap();
        let others: Vec<_> = vars
            .unwrap()
            .1
            .split(',')
            .map(|num| num.parse::<u64>().unwrap())
            .collect();

        input_map.insert(start, others);
    }

    let mut count_map = HashMap::<u64, u64>::new();
    let mut count = 0;
    let mut seen: Vec<u64> = Vec::new();

    for (key, values) in &input_map {
        println!("{key} -> {:?}", values);
        count_map.insert(*key, 1);
        count += 1;
        for num_id in values {
            trace(*num_id, &input_map, &mut seen, &mut count_map, count);
        }
    }
    println!("Count is {}", count);
}
