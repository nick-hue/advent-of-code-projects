use std::collections::{HashSet, VecDeque};
use std::fs;

#[derive(Debug)]
struct Region {
    grid: Vec<Vec<char>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

impl Region {
    pub fn from(text: &str) -> Region {
        let grid: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();

        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        for (r, row) in grid.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == '@' {
                    robots.push((r, c));
                }
                if cell == 'S' {
                    shelters.push((r, c));
                }
            }
        }

        Region {
            grid,
            robots,
            shelters,
        }
    }
}

fn bfs_all(
    grid: &[Vec<char>],
    starts: &[(usize, usize)],
    goals: &[(usize, usize)],
) -> Option<usize> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(starts.to_vec());
    queue.push_back((starts.to_vec(), 0));

    while let Some((robots, dist)) = queue.pop_front() {
        if robots == goals {
            return Some(dist);
        }

        for dir in 0..4 {
            let mut next: Vec<(usize, usize)> = Vec::new();
            for &(r, c) in &robots {
                let direction_list = [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)];
                let (nr, nc): (usize, usize) = direction_list[dir];

                if grid[nr][nc] != '#' {
                    next.push((nr, nc));
                } else {
                    next.push((r, c));
                }
            }
            if visited.insert(next.clone()) {
                queue.push_back((next, dist + 1));
            }
        }
    }

    None
}

fn main() {
    //let input = fs::read_to_string("input_small.txt").unwrap();
    let input = fs::read_to_string("input.txt").unwrap();

    let regions: Vec<Region> = input.split("\n\n").map(Region::from).collect();

    //println!("{:?}", regions);
    //println!("{:?}", regions.len());

    let mut total = 1;
    for region in &regions {
        total *= bfs_all(&region.grid, &region.robots, &region.shelters).unwrap();
    }

    println!("min steps: {:?}", total);
}
