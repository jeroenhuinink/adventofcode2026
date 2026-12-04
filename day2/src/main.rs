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

fn parse_line(line: &str) -> Vec<char> {
    line.chars().collect()
}

fn find_distance(from: char, to: char) -> u16 {
    let chain = "roygbv";
    let from_pos = chain.find(from).unwrap();
    let to_pos: usize = chain.find(to).unwrap();
    let mut dist: i16 = i16::try_from(to_pos).unwrap() - i16::try_from(from_pos).unwrap();
    if dist <= 0 {
        dist = dist + 6;
    }
    u16::try_from(dist).unwrap()
}

fn count_steps(input: &Vec<char>) -> u16 {
    let mut start = 'r';
    let mut sum: u16 = 0;
    for c in input {
        sum = sum + find_distance(start, *c);
        start = *c;
    }
    sum
}

fn color_index(c: char) -> Option<usize> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn count_colors(chars: Vec<char>) -> [u16; 6] {
    let mut counts = [0; 6];
    for c in chars {
        if let Some(i) = color_index(c) {
            counts[i] += 1;
        }
    }
    counts
}

fn find_biggest_step(counts: &mut [u16; 6]) -> u32 {
    let mut current: u16 = 0;
    let mut sum: u32 = 0;
    let mut offset = 6;

    while offset > 0 {
        let remaining = counts[((current + offset) % 6) as usize];
        if remaining > 0 {
            counts[((current + offset) % 6) as usize] -= 1;
            sum += u32::from(offset);
            current = (current + offset) % 6;
            offset = 6;
        } else {
            offset -= 1;
        }
    }
    sum
}

fn a() {
    let test_input1 = "roygbv".chars().collect();
    let expected1 = 11;
    let test_input2 = "vbgyor".chars().collect();
    let expected2 = 30;
    let test_input3 = "vvvvvv".chars().collect();
    let expected3 = 35;

    let actual1 = count_steps(&test_input1);
    assert_eq!(actual1, expected1);

    let actual2 = count_steps(&test_input2);
    assert_eq!(actual2, expected2);

    let actual3 = count_steps(&test_input3);
    assert_eq!(actual3, expected3);

    let input = &read_file("input.txt")[0];
    let chars = parse_line(&input);
    let result = count_steps(&chars);
    println!("{}", result);
}

fn b() {
    let test_input0 = "rybryb".chars().collect();
    let expected0 = 32;

    let test_input1 = "vrvbvg".chars().collect();
    let expected1 = 33;
    let test_input2 = "groovyyoyo".chars().collect();
    let expected2 = 55;
    let test_input3 = "roygbvroygbvroygbv".chars().collect();
    let expected3 = 103;

    let mut colors0 = count_colors(test_input0);
    let actual0 = find_biggest_step(&mut colors0);
    assert_eq!(actual0, expected0);

    let mut colors1 = count_colors(test_input1);
    let actual1 = find_biggest_step(&mut colors1);
    assert_eq!(actual1, expected1);

    let mut colors2 = count_colors(test_input2);
    let actual2 = find_biggest_step(&mut colors2);
    assert_eq!(actual2, expected2);

    let mut colors3 = count_colors(test_input3);
    let actual3 = find_biggest_step(&mut colors3);
    assert_eq!(actual3, expected3);

    let input = &read_file("input.txt")[0];
    let chars = parse_line(&input);
    let mut colors = count_colors(chars);
    let result = find_biggest_step(&mut colors);
    println!("{}", result);
}

fn main() {
    a();
    b();
}
