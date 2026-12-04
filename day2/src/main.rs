use std::fs::File;
use std::io::{self, BufRead};

fn read_file(path: &str) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    io::BufReader::new(file).lines().collect()
}

fn invalid_color(color: char) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("invalid color: {color:?}"),
    )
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

fn find_distance(from: char, to: char) -> io::Result<usize> {
    let from_pos = color_index(from).ok_or_else(|| invalid_color(from))?;
    let to_pos = color_index(to).ok_or_else(|| invalid_color(to))?;

    let distance = (to_pos + 6 - from_pos - 1) % 6 + 1;
    Ok(distance)
}

fn count_steps(input: &str) -> io::Result<usize> {
    let mut previous = 'r';
    let mut sum = 0;

    for color in input.chars() {
        sum += find_distance(previous, color)?;
        previous = color;
    }

    Ok(sum)
}

fn count_colors(input: &str) -> io::Result<[u16; 6]> {
    let mut counts = [0; 6];

    for color in input.chars() {
        let index = color_index(color).ok_or_else(|| invalid_color(color))?;
        counts[index] += 1;
    }

    Ok(counts)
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

fn a() -> io::Result<()> {
    assert_eq!(count_steps("roygbv")?, 11);
    assert_eq!(count_steps("vbgyor")?, 30);
    assert_eq!(count_steps("vvvvvv")?, 35);

    let lines = read_file("input.txt")?;
    let input = lines
        .first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "input file is empty"))?;
    let result = count_steps(input)?;

    println!("{}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    assert_eq!(find_biggest_step(&mut count_colors("rybryb")?), 32);
    assert_eq!(find_biggest_step(&mut count_colors("vrvbvg")?), 33);
    assert_eq!(find_biggest_step(&mut count_colors("groovyyoyo")?), 55);
    assert_eq!(
        find_biggest_step(&mut count_colors("roygbvroygbvroygbv")?),
        103
    );

    let lines = read_file("input.txt")?;
    let input = lines
        .first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "input file is empty"))?;
    let result = find_biggest_step(&mut count_colors(input)?);
    println!("{}", result);
    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
