use std::{collections::BTreeMap, fs};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn new(x: usize, y: usize) -> Point {
        Point { x, y }
    }
}

pub fn build_matrix(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect()
}

pub fn get_points(matrix: &[Vec<u8>]) -> Vec<Point> {
    matrix
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(c, val)| (*val == b'#').then_some(Point::new(c, r)))
        })
        .collect()
}

pub fn make_row_map(points: &Vec<Point>) -> BTreeMap<usize, Vec<Point>> {
    let mut point_map = BTreeMap::<usize, Vec<Point>>::new();

    for point in points {
        point_map.entry(point.y).or_default().push(*point);
    }

    point_map
}

pub fn is_tree(x: usize, y: usize, matrix: &[Vec<u8>]) -> bool {
    if x >= matrix[0].len() || y >= matrix.len() {
        return false;
    }
    matrix[y][x] == b'#'
}

pub fn count_rectangles(points_map: &BTreeMap<usize, Vec<Point>>, matrix: &[Vec<u8>]) -> usize {
    let mut count = 0;

    for (row_ind, row_points) in points_map {
        for point in row_points {
            for right in row_points.iter().filter(|p| p.x > point.x) {
                for y in row_ind + 1..matrix.len() {
                    if is_tree(point.x, y, matrix) && is_tree(right.x, y, matrix) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

pub fn count_squares(points_map: &BTreeMap<usize, Vec<Point>>, matrix: &[Vec<u8>]) -> usize {
    let mut count = 0;

    for (row_ind, row_points) in points_map {
        for point in row_points {
            for right in row_points.iter().filter(|p| p.x > point.x) {
                // the top edge's width fixes the side, so the bottom edge has only one possible row
                let y = row_ind + (right.x - point.x);
                if is_tree(point.x, y, matrix) && is_tree(right.x, y, matrix) {
                    count += 1;
                }
            }
        }
    }

    count
}

fn main() {
    //let input = fs::read_to_string("input_small.txt").unwrap();
    let input = fs::read_to_string("input.txt").unwrap();

    let matrix = build_matrix(&input);
    let points = get_points(&matrix);
    let points_map = make_row_map(&points);

    println!("Rectangles : {}", count_rectangles(&points_map, &matrix));
    println!("Squares : {}", count_squares(&points_map, &matrix));
}
