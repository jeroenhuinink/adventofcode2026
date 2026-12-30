use std::fs::{File, read_to_string};
use std::io::{self, BufRead};

fn read_file(path: &str) -> io::Result<Vec<String>> {
    Ok(read_to_string(path)?
        .lines()
        .map(|s| s.to_string())
        .collect())
}

fn parse_lines(lines: &[String]) -> Vec<Vec<bool>> {
    let mut grid = vec![vec![false; lines[0].len()]; lines.len()];
    for (i, line) in lines.iter().enumerate() {
        for (j, c) in line.chars().enumerate() {
            grid[i][j] = c == '#';
        }
    }
    grid
}

fn solve_a(grid: &[Vec<bool>]) -> io::Result<usize> {
    Ok(0)
}

fn solve_b(grid: &[Vec<bool>]) -> io::Result<usize> {
    Ok(0)
}

fn a() -> io::Result<()> {
    assert_eq!(0, 0);

    let lines = read_file("input.txt")?;
    let result = solve_a(&parse_lines(&lines))?;
    println!("A: {}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    assert_eq!(0, 0);

    let lines = read_file("input.txt")?;
    let result = solve_b(&parse_lines(&lines))?;
    println!("B: {}", result);

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
