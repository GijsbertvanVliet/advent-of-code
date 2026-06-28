use std::fmt::{Display, Formatter};
use crate::common::{get_all_tuples, get_at_index_vector, read_file_multiple_lines};

pub fn get_largest_area() {
    let lines = read_file_multiple_lines("resources/day9Input.txt").unwrap();
    let coordinates: Vec<Coordinate> = lines.into_iter().map(|line| Coordinate::from_line(&line)).collect();
    let max_area = get_biggest_area(&coordinates);
    println!("biggest area = {}", max_area);
}

fn get_area(c1: &Coordinate, c2: &Coordinate) -> usize {
    let x = c1.x.abs_diff(c2.x) + 1;
    let y = c1.y.abs_diff(c2.y) + 1;
    x * y
}

fn get_biggest_area(coordinates: &Vec<Coordinate>) -> usize {
    let coordinate_index_tuples: Vec<(usize, usize)> = get_all_tuples(coordinates);
    let coordinate_tuples: Vec<(&Coordinate, &Coordinate)> = coordinate_index_tuples.into_iter().map(|(i, j)| (get_at_index_vector(coordinates, &i), get_at_index_vector(coordinates, &j))).collect();
    let mut max: usize = 0;
    for coordinate_tuple in coordinate_tuples {
        let area = get_area(coordinate_tuple.0, coordinate_tuple.1);
        if area > max {
            max = area;
        }
    }
    max
}

#[derive(Copy, Clone, PartialEq, Debug)]
struct Coordinate {
    x: usize,
    y: usize
}

impl Coordinate {
    fn from_line(line: &str) -> Coordinate {
        let mut parts = line.split(',');
        let x = parts.next().unwrap().parse::<usize>().unwrap();
        let y = parts.next().unwrap().parse::<usize>().unwrap();
        Coordinate{x, y}
    }
}

impl Display for Coordinate {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_get_area() {
        let c1 = Coordinate::from_line(&"2,5");
        let c2 = Coordinate::from_line(&"9,7");
        assert_eq!(get_area(&c1, &c2), 24)
    }
}
