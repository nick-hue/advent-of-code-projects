use std::collections::VecDeque;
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

fn bfs(grid: &[Vec<char>], start: (usize, usize), goal: (usize, usize)) -> Option<usize> {
    let mut visited = vec![vec![false; grid[0].len()]; grid.len()];
    let mut queue = VecDeque::new();

    visited[start.0][start.1] = true;
    queue.push_back((start, 0));

    while let Some(((r, c), dist)) = queue.pop_front() {
        if (r, c) == goal {
            return Some(dist);
        }

        for (nr, nc) in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)] {
            if !visited[nr][nc] && grid[nr][nc] != '#' {
                visited[nr][nc] = true;
                queue.push_back(((nr, nc), dist + 1))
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
        let mut distances: Vec<usize> = vec![];
        for (&start, &goal) in region.robots.iter().zip(&region.shelters) {
            distances.push(bfs(&region.grid, start, goal).unwrap());
        }
        total *= distances.iter().sum::<usize>();
    }

    println!("min steps: {:?}", total);
}
