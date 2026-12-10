use std::collections::HashMap;
use std::fs;

fn main() {
    //let input = fs::read_to_string("input_small.txt")
    //   .unwrap()
    // .trim()
    //.to_string();
    let input = fs::read_to_string("input.txt").unwrap().trim().to_string();

    let mut waypoint_map: HashMap<char, i32> = HashMap::new();
    waypoint_map.insert('r', 1);
    waypoint_map.insert('o', 2);
    waypoint_map.insert('y', 3);
    waypoint_map.insert('g', 4);
    waypoint_map.insert('b', 5);
    waypoint_map.insert('v', 6);

    //let programs = vec!["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
    let programs = vec![input];
    println!("{:?}", programs);

    for (program_item, spaces) in &waypoint_map {
        println!("{} -> {}", program_item, spaces);
    }
    //let mut program = "robbvb".chars().peekable();

    for program in &programs {
        //map the program
        let mut mapped_program = map_program(program.chars());

        println!(
            "-> Total {}",
            run_efficient_program(&waypoint_map, &mut mapped_program)
        );
    }
}

pub fn map_program(program: impl Iterator<Item = char>) -> HashMap<char, i32> {
    let mut distances: HashMap<char, i32> = HashMap::new();

    for waypoint in program {
        *distances.entry(waypoint).or_insert(0) += 1;
    }
    distances
}

pub fn get_move_spaces(num_item: i32, num_next_item: i32, map_len: i32) -> i32 {
    if num_item == num_next_item {
        return map_len;
    }
    (num_next_item + map_len - num_item) % map_len
}

pub fn run_efficient_program(
    map: &HashMap<char, i32>,
    mapped_program: &mut HashMap<char, i32>,
) -> i32 {
    let mut total: i32 = 0;

    let mut item = 'r';
    while mapped_program.values().any(|&count| count > 0) {
        print!("{item}");
        let (next_item, next_dist) = get_best_char_by_dist(item, map, mapped_program);
        *mapped_program.get_mut(&next_item).unwrap() -= 1;

        total += next_dist;
        item = next_item;
    }

    total
}

pub fn get_best_char_by_dist(
    item: char,
    map: &HashMap<char, i32>,
    mapped_program: &mut HashMap<char, i32>,
) -> (char, i32) {
    // Current spot number
    let num_item = map.get(&item).unwrap();
    // calculate each new distance (distances map)
    let distances_map = make_new_distances_map(*num_item, map);

    let (best_char, best_dist) = distances_map
        .into_iter()
        .filter(|(c, _)| mapped_program.get(c).is_some_and(|&n| n > 0))
        .max_by_key(|&(_, v)| v)
        .unwrap();
    (best_char, best_dist)
}

pub fn make_new_distances_map(num_item: i32, map: &HashMap<char, i32>) -> HashMap<char, i32> {
    let mut distances: HashMap<char, i32> = HashMap::new();

    for (&waypoint, &num_waypoint) in map {
        distances.insert(
            waypoint,
            get_move_spaces(num_item, num_waypoint, map.len().try_into().unwrap()),
        );
    }

    distances
}
