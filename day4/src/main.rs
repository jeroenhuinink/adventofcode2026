use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, BufRead}; // or HashSet

fn read_file(path: &str) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    io::BufReader::new(file).lines().collect()
}

fn equals_or_question(b: char, p: char) -> bool {
    b == p || b == '?'
}

fn matches(barcode: &str, pattern: &str) -> bool {
    barcode
        .chars()
        .zip(pattern.chars().cycle())
        .all(|(b, p)| equals_or_question(b, p))
}

fn tokens(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=b.len() {
        if i == b.len() || (b[i] == b'?') != (b[i - 1] == b'?') {
            out.push(&s[start..i]);
            start = i;
        }
    }
    out
}

fn find_minimum_number_of_instructions(barcode: &str) -> usize {
    let unique: BTreeSet<char> = barcode
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .filter(|c| *c != '?')
        .collect();
    println!("{:?}", unique);
    let tokenized = tokens(barcode);
    println!("{:?}", tokenized);
    for _ in 1..barcode.len() {
        let pattern: String = unique.iter().collect();
        if matches(barcode, &pattern) {
            return pattern.len();
        }
    }

    barcode.len()
}

fn solve_a<S: AsRef<str>>(barcodes: &[S]) -> io::Result<usize> {
    let mut sum = 0;
    for barcode in barcodes {
        sum += find_minimum_number_of_instructions(barcode.as_ref());
    }
    Ok(sum)
}

fn solve_b<S: AsRef<str>>(barcodes: &[S]) -> io::Result<usize> {
    Ok(0)
}

fn a() -> io::Result<()> {
    assert_eq!(
        solve_a(
            &"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            .lines()
            .collect::<Vec<_>>()
        )?,
        16
    );

    let lines = read_file("input.txt")?;
    let result = solve_a(&lines)?;
    println!("{}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    assert_eq!(0, 0);

    let lines = read_file("input.txt")?;
    let result = solve_b(&lines)?;
    println!("{}", result);

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
