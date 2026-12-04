use std::cmp::max;
use std::fs::File;
use std::io::{self, BufRead};

fn read_file(path: &str) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    io::BufReader::new(file).lines().collect()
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

fn find_squares(grid: &[Vec<bool>]) -> io::Result<usize> {
    let mut count = 0;

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] {
                for size in 1..(max(grid.len(), grid[i].len())) {
                    if i + size < grid.len()
                        && j + size < grid[i].len()
                        && grid[i][j]
                        && grid[i + size][j]
                        && grid[i][j + size]
                        && grid[i + size][j + size]
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    Ok(count)
}

fn find_rotated_squares(grid: &[Vec<bool>]) -> io::Result<usize> {
    let mut count = 0;

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            for size in 1..(max(grid.len(), grid[i].len())) {
                for rotation in 0..size {
                    if j + rotation < grid[i].len()
                        && i + rotation < grid.len()
                        && i + size < grid.len()
                        && j + size < grid[i].len()
                        && grid[i][j + rotation]
                        && grid[i + rotation][j + size]
                        && grid[i + size][j + (size - rotation)]
                        && grid[i + (size - rotation)][j]
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    Ok(count)
}

fn a() -> io::Result<()> {
    let input1 = "#####
#####
#####
#####
#####"
        .lines()
        .map(|s| s.to_string())
        .collect::<Vec<String>>();

    let result1 = find_squares(&parse_lines(&input1))?;
    assert_eq!(result1, 30);

    let result = read_file("input.txt")?;
    let result = find_squares(&parse_lines(&result))?;
    println!("{}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    assert_eq!(
        find_rotated_squares(&parse_lines(
            &"#...#
.....
.....
.....
#...#"
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        1
    );

    assert_eq!(
        find_rotated_squares(&parse_lines(
            &".#...
....#
.....
#....
...#."
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        1
    );

    assert_eq!(
        find_rotated_squares(&parse_lines(
            &"..#..
.....
#...#
.....
..#.."
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        1
    );

    assert_eq!(
        find_rotated_squares(&parse_lines(
            &"....#..
.......
#......
.......
......#
.......
..#...."
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        1
    );

    assert_eq!(
        find_rotated_squares(&parse_lines(
            &"..#....
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        6
    );

    assert_eq!(
        find_rotated_squares(&parse_lines(
            &"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        6
    );

    assert_eq!(
        find_rotated_squares(&parse_lines(
            &"#.###
.##.#
##.##
.#.#.
.##.#"
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        5
    );

    assert_eq!(
        find_rotated_squares(&parse_lines(
            &"#######
#######
#######
#######
#######
#######
#######"
                .lines()
                .map(|s| s.to_string())
                .collect::<Vec<String>>()
        ))?,
        196
    );

    let result = read_file("input.txt")?;
    let result = find_rotated_squares(&parse_lines(&result))?;
    println!("{}", result);

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
