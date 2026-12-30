use std::fs::read_to_string;
use std::io;

fn read_file(path: &str) -> io::Result<Vec<String>> {
    Ok(read_to_string(path)?
        .lines()
        .map(|s| s.to_string())
        .collect())
}

fn fits(barcode: &str, len: usize) -> bool {
    for i in 0..barcode.len().min(len) {
        let nth_chars = barcode
            .chars()
            .skip(i)
            .step_by(len)
            .filter(|c| c != &'?')
            .collect::<Vec<char>>();

        if !nth_chars.iter().all(|&c| c == '?' || c == nth_chars[0]) {
            return false;
        }
    }
    true
}

fn find_minimum_number_of_instructions(barcode: &str, len: usize) -> usize {
    if !fits(barcode, len) {
        return find_minimum_number_of_instructions(barcode, len + 1);
    }

    len
}

fn solve_a(barcodes: &[String]) -> io::Result<usize> {
    let mut sum = 0;
    for barcode in barcodes {
        sum += find_minimum_number_of_instructions(barcode, 1);
    }
    Ok(sum)
}

fn solve_b(barcodes: &str) -> io::Result<usize> {
    Ok(find_minimum_number_of_instructions(barcodes, 1))
}

fn a() -> io::Result<()> {
    let lines = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
    .lines()
    .map(|s| s.to_string())
    .collect::<Vec<_>>();
    assert_eq!(solve_a(&lines)?, 16);

    let lines = read_file("input.txt")?;
    let result = solve_a(&lines)?;
    println!("{}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    assert_eq!(0, 0);

    let lines = read_file("input.txt")?;
    let result = solve_b(&lines.join(""))?;
    println!("{}", result);

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
