use std::collections::HashMap;
use std::fs;

fn main() {
    //let input = fs::read_to_string("input_small.txt").unwrap();
    let input = fs::read_to_string("input.txt").unwrap();

    let mut nums: HashMap<i32, i32> = HashMap::new();

    for line in input.lines() {
        println!("{line}");
        *nums.entry(line.parse::<i32>().unwrap()).or_insert(0) += 1;
    }

    for (key, value) in &nums {
        println!("{key}: {value}");
    }

    let mut hash_vec: Vec<(&i32, &i32)> = nums.iter().collect();
    println!("{:?}", hash_vec);
    hash_vec.sort_unstable_by(|a, b| a.1.cmp(b.1));
    hash_vec.truncate(3);

    for (key, value) in &hash_vec {
        println!("{key}: {value}");
    }

    let result = hash_vec
        .iter()
        .map(|(key, _)| **key)
        .reduce(|a, b| a * b)
        .unwrap();

    println!("{result}");
}
