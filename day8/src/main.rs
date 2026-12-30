use std::fs::read_to_string;
use std::io;

fn read_file(path: &str) -> io::Result<Vec<String>> {
    Ok(read_to_string(path)?
        .lines()
        .map(|line| line.to_string())
        .collect())
}

fn parse_lines(lines: &[String]) -> (String, u64, u64) {
    let seed = lines[0].strip_prefix("Seed: ").unwrap().to_string();
    let start = lines[1]
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<u64>()
        .unwrap();
    let length = lines[2]
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<u64>()
        .unwrap();
    (seed, start, length)
}

fn password_extension(current: &str, step: usize) -> String {
    let mut new = current.to_string();
    let from = step - 1;
    let to = 2 * step - 1;
    for i in from..to {
        new.push(current.chars().nth(to - (i - from) - 1).unwrap());
    }
    new.to_string()
}

fn solve_a(seed: &str, start: u64, length: u64) -> io::Result<String> {
    let mut candidate = seed.to_string();
    let mut step: usize = 1;
    while candidate.len() < (start + length) as usize {
        candidate = password_extension(&candidate, step);
        step += 1;
    }
    Ok(candidate[(start - 1) as usize..(start + length - 1) as usize].to_string())
}

fn source(mut p: u64, s: u64) -> u64 {
    while p > s {
        let q = p - s;
        let n = ((8 * q - 7).isqrt() + 1) / 2;
        p = n * (n + 3) / 2 - q;
    }
    p // 1-indexed position in the seed
}

fn solve_b(seed: &str, start: u64, length: u64) -> io::Result<String> {
    let seed = seed.to_string();
    let mut password = String::new();
    for i in 0..length {
        password.push(
            seed.chars()
                .nth((source(start + i, seed.len() as u64) - 1) as usize)
                .unwrap(),
        );
    }
    Ok(password)
}

fn a() -> io::Result<()> {
    let lines = "Seed: abcde
Password start: 60
Password length: 8"
        .lines()
        .map(|line| line.to_string())
        .collect::<Vec<String>>();
    let (seed, start, length) = parse_lines(&lines);
    let expected = "dceacbed";
    let actual = solve_a(&seed, start, length)?;
    assert_eq!(actual, expected);

    let lines = read_file("input.txt")?;
    let (seed, start, length) = parse_lines(&lines);
    let result = solve_b(&seed, start, length)?;
    println!("A: {}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    assert_eq!(0, 0);

    let lines = read_file("input.txt")?;
    let (seed, start, length) = parse_lines(&lines);
    let result = solve_b(&seed, start + 100000000000000, length)?;
    println!("B: {}", result);

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
