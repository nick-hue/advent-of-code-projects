use circular_buffer::CircularBuffer;
use std::fs;

#[derive(Debug)]
pub struct Config {
    seed: String,
    pass_start: usize,
    pass_len: usize,
}

impl Config {
    pub fn from(input: &str) -> Config {
        let mut lines = input.lines();

        let seed = lines.next().unwrap().split_once(':').unwrap().1.trim();
        let pass_start: usize = lines
            .next()
            .unwrap()
            .split_once(':')
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap();
        let pass_len: usize = lines
            .next()
            .unwrap()
            .split_once(':')
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap();

        Config {
            seed: seed.to_string(),
            pass_start,
            pass_len,
        }
    }
}

fn main() {
    let input = fs::read_to_string("input_small.txt").unwrap();
    //let input = fs::read_to_string("input.txt").unwrap();

    let config = Config::from(&input);

    println!("{:?}", config);

    let mut word: String = config.seed.to_string();
    let mut chars_count = 0;

    while word.len() < config.pass_start + config.pass_len {
        println!("Step : {chars_count}");
        let part: String = word[chars_count..2 * chars_count + 1]
            .chars()
            .rev()
            .collect();

        word.push_str(&part);
        println!("word: {word}");
        //println!("Part i got {}", part);
        chars_count += 1;
    }

    println!(
        "Final {}\nFinal dceacbed",
        &word[config.pass_start - 1..config.pass_start + config.pass_len - 1]
    );
}
