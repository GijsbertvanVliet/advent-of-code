use crate::common::{exists, get_at_index_vector, read_file_multiple_lines, get_all_tuples};
use std::cmp::{max, min};
use std::fmt::{Display, Formatter};

pub fn get_largest_contained_area() {
    let lines = read_file_multiple_lines("resources/day9Input.txt").unwrap();
    get_largest_contained_area_from(&lines);
}

fn get_largest_contained_area_from(lines: &Vec<String>) {
    let coordinates: Vec<Coordinate> = lines
        .into_iter()
        .map(|line| Coordinate::from_line(&line))
        .collect();

    let edges = get_edges(&coordinates);

    // Sanity check that the painted figure contains one clearly defined inside
    check_if_edges_intersect(&edges);
    check_if_edges_lie_in_extension(&edges);

    let coordinate_tuples: Vec<(&Coordinate, &Coordinate)> = get_all_tuples(&coordinates);
    println!("checking {} rectangles", coordinate_tuples.len());
    let mut count = 0;
    let mut max_size = 0;
    for (a, b) in coordinate_tuples {
        let size = get_rectangular_size(a, b);
        if size > max_size && is_valid(a, b, &edges) {
            max_size = size;
        }
    }
    println!("largest area: {}", max_size);
}

fn get_edges(coordinates: &Vec<Coordinate>) -> Vec<Edge> {
    let mut tuples: Vec<(usize, usize)> = vec![];
    for start_index in 0..coordinates.len() {
        let end_index = if start_index == coordinates.len() - 1 {
            0
        } else {
            start_index + 1
        };
        tuples.push((start_index, end_index))
    }
    tuples
        .iter()
        .map(|(x, y)| {
            Edge::from_coordinates(
                get_at_index_vector(coordinates, x),
                get_at_index_vector(coordinates, y),
            )
        })
        .collect()
}

fn is_valid(a: &Coordinate, b: &Coordinate, edges: &Vec<Edge>) -> bool {
    let (left, right) = (a.x.min(b.x), a.x.max(b.x));
    let (top, bottom) = (a.y.min(b.y), a.y.max(b.y));

    let crossed = edges.iter().any(|edge| {
        let (x1, x2, y1, y2) = match *edge {
            Edge::HorizontalEdge { x1, x2, y } => (x1.min(x2), x1.max(x2), y, y),
            Edge::VerticalEdge { x, y1, y2 } => (x, x, y1.min(y2), y1.max(y2)),
        };
        x1 < right && x2 > left && y1 < bottom && y2 > top
    });

    let center = Coordinate { x: (left + right) / 2, y: (top + bottom) / 2 };
    !crossed && center.lies_on_the_inside(edges)
}

fn get_rectangular_size(first: &Coordinate, second: &Coordinate) -> usize {
    (first.x.abs_diff(second.x) + 1) * (first.y.abs_diff(second.y) + 1)
}

static MINIMAL: usize = 0;
static MAXIMAL: usize = 100000;

fn check_if_edges_intersect(edges: &Vec<Edge>) {
    for start_index in 0..edges.len() {
        for end_index in start_index + 1..edges.len() {
            let edge1 = get_at_index_vector(edges, &start_index);
            let edge2 = get_at_index_vector(edges, &end_index);
            let intersects = edge1.intersects(&edge2);
            if intersects {
                println!("edged {} and {} intersect", edge1, edge2)
            }
        }
    }
}

fn check_if_edges_lie_in_extension(edges: &Vec<Edge>) {
    let vertical_edges: Vec<&Edge> = edges
        .iter()
        .filter(|&edge| match edge {
            Edge::HorizontalEdge { .. } => false,
            Edge::VerticalEdge { .. } => true,
        })
        .collect();

    let horizontal_edges: Vec<&Edge> = edges
        .iter()
        .filter(|&edge| match edge {
            Edge::HorizontalEdge { .. } => true,
            Edge::VerticalEdge { .. } => false,
        })
        .collect();

    for i in 0..horizontal_edges.len() {
        for j in (i + 1)..horizontal_edges.len() {
            let first = *get_at_index_vector(&horizontal_edges, &i);
            let second = *get_at_index_vector(&horizontal_edges, &j);
            if first.lies_in_extension_of(second) {
                println!("error found with {} and {}", first, second)
            }
        }
    }

    for i in 0..vertical_edges.len() {
        for j in (i + 1)..vertical_edges.len() {
            let first = *get_at_index_vector(&vertical_edges, &i);
            let second = *get_at_index_vector(&vertical_edges, &j);
            if first.lies_in_extension_of(second) {
                println!("error found with {} and {}", first, second)
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Edge {
    HorizontalEdge { x1: usize, x2: usize, y: usize },
    VerticalEdge { x: usize, y1: usize, y2: usize },
}

impl Display for Edge {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Edge::HorizontalEdge { x1, x2, y } => {
                write!(f, "x1 = {}, x2 = {}, y = {}", x1, x2, y)
            }
            Edge::VerticalEdge { x, y1, y2 } => {
                write!(f, "x = {}, y1 = {}, y2 = {}", x, y1, y2)
            }
        }
    }
}

impl Edge {
    fn from_coordinates(start: &Coordinate, end: &Coordinate) -> Edge {
        if start.x == end.x {
            Edge::VerticalEdge {
                x: start.x,
                y1: start.y,
                y2: end.y,
            }
        } else if start.y == end.y {
            Edge::HorizontalEdge {
                x1: start.x,
                x2: end.x,
                y: start.y,
            }
        } else {
            panic!(
                "Coordinates ${}, ${} are not placed either above or below each other.",
                start, end
            )
        }
    }

    fn intersects(&self, other: &Edge) -> bool {
        match (self, other) {
            (Edge::HorizontalEdge { .. }, Edge::HorizontalEdge { .. }) => false,
            (Edge::VerticalEdge { .. }, Edge::VerticalEdge { .. }) => false,
            (Edge::HorizontalEdge { x1, x2, y }, Edge::VerticalEdge { x, y1, y2 }) => {
                lies_between(&x1, &x2, &x) && lies_between(&y1, &y2, &y)
            }
            (Edge::VerticalEdge { x, y1, y2 }, Edge::HorizontalEdge { x1, x2, y }) => {
                lies_between(&x1, &x2, &x) && lies_between(&y1, &y2, &y)
            }
        }
    }

    fn lies_in_extension_of(&self, other: &Edge) -> bool {
        match (self, other) {
            (
                Edge::HorizontalEdge {
                    x1: self_x1,
                    x2: self_x2,
                    y: self_y,
                },
                Edge::HorizontalEdge {
                    x1: other_x1,
                    x2: other_x2,
                    y: other_y,
                },
            ) => self_y == other_y,
            (
                Edge::VerticalEdge {
                    x: self_x,
                    y1: self_y1,
                    y2: self_y2,
                },
                Edge::VerticalEdge {
                    x: other_x,
                    y1: other_y1,
                    y2: other_y2,
                },
            ) => self_x == other_x,
            (Edge::HorizontalEdge { .. }, Edge::VerticalEdge { .. }) => false,
            (Edge::VerticalEdge { .. }, Edge::HorizontalEdge { .. }) => false,
        }
    }

    fn is_horizontal(&self) -> bool {
        match self {
            Edge::HorizontalEdge { .. } => true,
            _ => false,
        }
    }

    fn is_vertical(&self) -> bool {
        match self {
            Edge::VerticalEdge { .. } => true,
            _ => false,
        }
    }

    fn lies_on_the_inside(&self, edges: &Vec<Edge>) -> bool {
        self.coordinates().iter().all(|coordinate| {coordinate.lies_on_the_inside(edges)})
    }

    fn coordinates(&self) -> Vec<Coordinate> {
        match *self {
            Edge::HorizontalEdge { x1, x2, y } => (x1.min(x2)..=x1.max(x2))
                .map(|x| Coordinate { x, y })
                .collect(),
            Edge::VerticalEdge { x, y1, y2 } => (y1.min(y2)..=y1.max(y2))
                .map(|y| Coordinate { x, y })
                .collect(),
        }
    }
}

fn lies_between(x1: &usize, x2: &usize, x: &usize) -> bool {
    if x1 == x2 {
        false
    } else if x1 < x2 {
        x > x1 && x < x2
    } else {
        x < x1 && x > x2
    }
}

fn is_odd(x: &usize) -> bool {
    x % 2 == 1
}

#[derive(Copy, Clone, PartialEq, Debug)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    fn from_line(line: &str) -> Coordinate {
        let mut parts = line.split(',');
        let x = parts.next().unwrap().parse::<usize>().unwrap();
        let y = parts.next().unwrap().parse::<usize>().unwrap();
        Coordinate { x, y }
    }

    fn lies_on_the_inside(&self, edges: &Vec<Edge>) -> bool {
        // if lies on an edge, true
        // else, check number of intersections. if odd, true, else false
        let lies_on_edge = exists(edges, |edge| self.lies_on_edge(edge));
        lies_on_edge || is_odd(&self.check_number_of_intersections(edges))
    }

    fn check_number_of_intersections(&self, edges: &Vec<Edge>) -> usize {
        // create horizontal lines to the edges, if coordinate lies on extension to the left, check intersections to the right
        let edge_to_the_left = Edge::HorizontalEdge {
            x1: MINIMAL,
            x2: self.x,
            y: self.y,
        };
        let edge_to_the_right = Edge::HorizontalEdge {
            x1: self.x,
            x2: MAXIMAL,
            y: self.y,
        };
        let horizontal_edge_on_same_row = edges
            .into_iter()
            .find(|&edge| edge.is_horizontal() && self.lies_on_extension_of(edge));
        let edge_to_use: Edge = match horizontal_edge_on_same_row {
            Some(edge) if self.lies_to_the_right_of(edge) => edge_to_the_right,
            _ => edge_to_the_left,
        };
        let intersecting_edges: Vec<&Edge> = edges
            .iter()
            .filter(|&edge| edge_to_use.intersects(edge))
            .collect();
        intersecting_edges.len()
    }

    fn lies_on_edge(&self, edge: &Edge) -> bool {
        match *edge {
            Edge::HorizontalEdge { x1, x2, y } => {
                self.y == y && (x1.min(x2)..=x1.max(x2)).contains(&self.x)
            }
            Edge::VerticalEdge { x, y1, y2 } => {
                self.x == x && (y1.min(y2)..=y1.max(y2)).contains(&self.y)
            }
        }
    }

    fn lies_on_extension_of(&self, edge: &Edge) -> bool {
        match edge {
            Edge::HorizontalEdge { x1, x2, y } => {
                self.y == *y && (self.x > max(*x1, *x2) || self.x < min(*x1, *x2))
            }
            Edge::VerticalEdge { x, y1, y2 } => {
                self.x == *x && (self.y > max(*y1, *y2) || self.y < min(*y1, *y2))
            }
        }
    }

    fn lies_to_the_right_of(&self, edge: &Edge) -> bool {
        match edge {
            Edge::HorizontalEdge { x1, x2, y } => max(x1, x2) < &self.x,
            Edge::VerticalEdge { x, y1, y2 } => x < &self.x,
        }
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
    fn count_number_of_intersections() {
        let lines = vec![
            String::from("1,1"),
            String::from("2,1"),
            String::from("2,2"),
            String::from("3,2"),
            String::from("3,4"),
            String::from("1,4"),
        ];
        let coordinates: Vec<Coordinate> = lines
            .into_iter()
            .map(|line| Coordinate::from_line(&line))
            .collect();

        let edges = get_edges(&coordinates);
        let c_middle = Coordinate { x: 2, y: 3 };
        let number_of_intersections_c_middle = c_middle.check_number_of_intersections(&edges);
        let c_outside = Coordinate { x: 4, y: 3 };
        let number_of_intersections_c_outside = c_outside.check_number_of_intersections(&edges);
        let c_on_extension = Coordinate { x: 3, y: 1 };
        let number_of_intersections_c_on_extension =
            c_on_extension.check_number_of_intersections(&edges);
        assert_eq!(number_of_intersections_c_middle, 1);
        assert_eq!(number_of_intersections_c_outside, 2);
        assert_eq!(number_of_intersections_c_on_extension, 0);
    }
}
