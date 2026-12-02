use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};

fn read_file(path: &str) -> Vec<String> {
    let file = File::open(path).expect("Could not open file");
    let reader = io::BufReader::new(file);

    reader
        .lines()
        .map(|line| line.expect("Could not read line"))
        .collect()
}

fn parse_lines(lines: Vec<String>) -> Vec<i32> {
    lines
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i32>().expect("Could not parse integer"))
        .collect()
}

fn find_three_most_occurrences(numbers: &[i32]) -> (i32, i32, i32) {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &v in numbers {
        *counts.entry(v).or_insert(0) += 1;
    }

    let mut by_freq: Vec<(i32, usize)> = counts.into_iter().collect();
    by_freq.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let top3: Vec<(i32, usize)> = by_freq.into_iter().take(3).collect();

    (top3[0].0, top3[1].0, top3[2].0)
}

fn calculate_product_of_top_three(numbers: &[i32]) -> i32 {
    let (a, b, c) = find_three_most_occurrences(numbers);
    a * b * c
}

fn find_three_least_occurrences(numbers: &[i32]) -> (i32, i32, i32) {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &v in numbers {
        *counts.entry(v).or_insert(0) += 1;
    }

    let mut by_freq: Vec<(i32, usize)> = counts.into_iter().collect();
    by_freq.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

    let bottom3: Vec<(i32, usize)> = by_freq.into_iter().take(3).collect();
    (bottom3[0].0, bottom3[1].0, bottom3[2].0)
}

fn calculate_product_of_bottom_three(numbers: &[i32]) -> i32 {
    let (a, b, c) = find_three_least_occurrences(numbers);
    a * b * c
}

fn a() {
    let test_input = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    let expected = 186276;
    let actual = calculate_product_of_top_three(&test_input);

    assert_eq!(actual, expected);

    let lines = read_file("input.txt");
    let numbers = parse_lines(lines);

    let result = calculate_product_of_top_three(&numbers);

    println!("{}", result);
}

fn b() {
    let test_input = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    let expected = 193050;
    let actual = calculate_product_of_bottom_three(&test_input);

    assert_eq!(actual, expected);

    let lines = read_file("input.txt");
    let numbers = parse_lines(lines);

    let result = calculate_product_of_bottom_three(&numbers);

    println!("{}", result);
}

fn main() {
    a();
    b();
}
