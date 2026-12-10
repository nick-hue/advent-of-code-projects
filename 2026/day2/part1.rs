use std::collections::HashMap;
use std::fs;
use std::iter::Peekable;

fn main() {
    //let input = fs::read_to_string("input_small.txt").unwrap();
    let input = fs::read_to_string("input.txt").unwrap().trim().to_string();

    let mut waypoint_map: HashMap<char, i32> = HashMap::new();
    waypoint_map.insert('r', 1);
    waypoint_map.insert('o', 2);
    waypoint_map.insert('y', 3);
    waypoint_map.insert('g', 4);
    waypoint_map.insert('b', 5);
    waypoint_map.insert('v', 6);

    //let programs = vec!["roygbv", "vbgyor", "vvvvvv"];
    let programs = vec![input];
    println!("{:?}", programs);

    for (program_item, spaces) in &waypoint_map {
        println!("{} -> {}", program_item, spaces);
    }
    //let mut program = "robbvb".chars().peekable();

    for program in &programs {
        // add r to the begging to signify starting point
        let passed_program = std::iter::once('r').chain(program.chars()).peekable();
        println!("Total {}", run_program(passed_program, &waypoint_map));
    }
}

pub fn get_move_spaces(num_item: i32, num_next_item: i32, map_len: i32) -> i32 {
    if num_item == num_next_item {
        return map_len;
    }
    (num_next_item + map_len - num_item) % map_len
}

pub fn run_program(
    mut program: Peekable<impl Iterator<Item = char>>,
    map: &HashMap<char, i32>,
) -> i32 {
    let mut total: i32 = 0;

    while let Some(item) = program.next() {
        if let Some(next_item) = program.peek() {
            //println!("Current: {item}, next: {next_item}");
            let num_item = map.get(&item).unwrap();
            let num_next_item = map.get(next_item).unwrap();
            //println!("Current: {:?}, next: {:?}", num_item, num_next_item);
            let spaces = get_move_spaces(*num_item, *num_next_item, map.len().try_into().unwrap());
            total += spaces;
            //println!("Move spaces: {spaces}");
            //println!("----------");
        }
    }

    total
}
