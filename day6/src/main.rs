use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

use std::io::{self};
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Mul<i32> for Point {
    type Output = Self;

    fn mul(self, d: i32) -> Self {
        Point {
            x: self.x * d,
            y: self.y * d,
        }
    }
}

impl Div<i32> for Point {
    type Output = Self;

    fn div(self, d: i32) -> Self {
        Point {
            x: self.x / d,
            y: self.y / d,
        }
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

struct Graph {
    edges: HashMap<u32, HashSet<u32>>,
}

impl Graph {
    fn distances(&self, start: u32) -> HashMap<u32, u32> {
        let mut distances: HashMap<u32, u32> = HashMap::new();
        distances.insert(start, 0);
        let mut queue = VecDeque::from([start]);

        while let Some(node) = queue.pop_front() {
            let current_distance = distances[&node];
            if let Some(neighbors) = self.edges.get(&node) {
                for &neighbor in neighbors {
                    if let Entry::Vacant(entry) = distances.entry(neighbor) {
                        entry.insert(current_distance + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        distances
    }

    fn corners(&self) -> impl Iterator<Item = u32> {
        self.edges
            .iter()
            .filter(|(_, n)| n.len() == 2)
            .map(|(&k, _)| k)
    }

    fn center(&self) -> Option<u32> {
        // Farthest distance to any corner, per node
        let mut farthest: HashMap<u32, u32> = HashMap::new();
        for corner in self.corners() {
            for (node, d) in self.distances(corner) {
                farthest
                    .entry(node)
                    .and_modify(|v| *v = (*v).max(d))
                    .or_insert(d);
            }
        }

        let Some(&min) = farthest.values().min() else {
            return None;
        };

        farthest
            .into_iter()
            .filter(|&(_, d)| d == min)
            .map(|(node, _)| node)
            .min()
    }
}

fn read_file(path: &str) -> io::Result<String> {
    std::fs::read_to_string(path)
}

fn parse_lines(input: &str) -> Graph {
    let mut edges: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.lines() {
        let (from, destinations) = line.split_once('-').expect("expected a '-' separator");

        let from: u32 = from.parse().unwrap();
        for to in destinations.split(',') {
            let to: u32 = to.parse().unwrap();
            edges.entry(from).or_default().insert(to);
            edges.entry(to).or_default().insert(from);
        }
    }
    Graph { edges }
}

fn solve_a(graph: &Graph) -> u32 {
    graph.center().expect("graph has a center")
}

fn cross(p: Point, q: Point) -> i32 {
    p.x * q.y - p.y * q.x
}

fn find_point(graph: &Graph, id: u32) -> Point {
    let mut corners = graph.corners();

    let c_a = corners.next().unwrap();
    let dists = graph.distances(c_a);
    let c_b = corners
        .filter(|&c| c != c_a)
        .min_by_key(|&c| dists[&c])
        .unwrap();
    let n = (dists.get(&c_b).unwrap() + 1) as i32;
    let dist = graph.distances(id);
    let d_a = dist[&c_a] as i32;
    let d_b = dist[&c_b] as i32;
    Point {
        x: (d_a - d_b + (n - 1)) / 2,
        y: (d_a + d_b - (n - 1)) / 2,
    }
}

fn solve_b(graph: &Graph, coords: (Point, Point, Point), id: u32) -> Point {
    let (c_1, c_2, c_3) = coords;
    let p_1 = find_point(graph, 1);
    let p_2 = find_point(graph, 2);
    let p_3 = find_point(graph, 3);
    let t = find_point(graph, id);
    let u = p_1 - p_2;
    let v = p_3 - p_1;
    let w = t - p_1;
    let d = cross(u, v);
    let a = cross(w, v);
    let b = cross(u, w);
    let u_ = c_1 - c_2;
    let v_ = c_3 - c_1;
    let offset = u_ * a + v_ * b;

    c_1 + (offset / d)
}

fn a() -> io::Result<()> {
    let test = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let graph = parse_lines(&test);
    let actual: u32 = solve_a(&graph);
    let expected: u32 = 6;
    assert_eq!(actual, expected);

    let graph = read_file("input.txt")?;
    let result = solve_a(&parse_lines(&graph));
    println!("{}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    let test = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let graph = parse_lines(&test);

    let actual: Point = solve_b(
        &graph,
        (
            Point { x: 11, y: 20 },
            Point { x: 10, y: 22 },
            Point { x: 12, y: 20 },
        ),
        7,
    );
    let expected = Point { x: 12, y: 22 };
    assert_eq!(actual, expected);

    let graph = read_file("input.txt")?;
    let result = solve_b(
        &parse_lines(&graph),
        (
            Point { x: 47, y: 30 },
            Point { x: 29, y: 59 },
            Point { x: 56, y: 35 },
        ),
        2026,
    );
    println!("{:?}", result);
    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
