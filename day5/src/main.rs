use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead};
use std::str::FromStr;

#[derive(Debug)]
enum Button {
    Append(char),
    Multiply(u32),
    Divide(u32),
    Replace(char, char),
    Oct,
    Bksp,
}

fn read_file(path: &str) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    io::BufReader::new(file).lines().collect()
}

fn split_parts(input: &str) -> Vec<&str> {
    input
        .split('[')
        .skip(1) // text before the first '['
        .filter_map(|s| s.split_once(']'))
        .map(|(inner, _)| inner)
        .collect()
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bksp" => return Ok(Button::Bksp),
            "oct" => return Ok(Button::Oct),
            _ => {}
        }

        let num = |n: &str| {
            n.chars()
                .next()
                .filter(|c| n.len() == 1 && c.is_ascii_digit())
                .ok_or_else(|| format!("invalid character in '{s}'"))
        };

        if let Some((from, to)) = s.split_once("->") {
            Ok(Button::Replace(num(from)?, num(to)?))
        } else if let Some(n) = s.strip_prefix('*') {
            Ok(Button::Multiply(
                n.parse::<u32>()
                    .map_err(|_| format!("invalid number in '{s}'"))?,
            ))
        } else if let Some(n) = s.strip_prefix('/') {
            Ok(Button::Divide(
                n.parse::<u32>()
                    .map_err(|_| format!("invalid number in '{s}'"))?,
            ))
        } else if !s.is_empty() {
            Ok(Button::Append(
                s.chars()
                    .next()
                    .ok_or_else(|| format!("invalid character in '{s}'"))?,
            ))
        } else {
            Err(format!("unknown operation: '{s}'"))
        }
    }
}

fn parse_line(line: &str) -> Result<Vec<Button>, String> {
    split_parts(line).into_iter().map(str::parse).collect()
}

impl Button {
    fn apply(&self, value: &str) -> String {
        match self {
            Button::Append(c) => {
                if value == "0" {
                    c.to_string()
                } else {
                    format!("{value}{c}")
                }
            }
            Button::Multiply(n) => (value.parse::<u32>().unwrap() * n).to_string(),
            Button::Divide(n) => (value.parse::<u32>().unwrap() / n).to_string(),
            Button::Replace(from, to) => value.replace(*from, &to.to_string()),
            Button::Oct => format!("{:o}", value.parse::<u32>().unwrap()),
            Button::Bksp => {
                let mut chars = value.chars();
                chars.next_back();
                match chars.as_str() {
                    "" => "0".to_owned(),
                    s => s.to_owned(),
                }
            }
        }
    }
}

fn is_useful_button(button: &Button, value: &str) -> bool {
    let res = button.apply(value);
    res != "0" || res == value
}

fn apply_buttons_a(
    buttons: &[Button],
    value: &str,
    press_count: usize,
    reachable: &mut HashSet<u32>,
) {
    if press_count == 3 {
        let value = value.parse::<u32>().unwrap();
        reachable.insert(value);
        return;
    }
    for button in buttons {
        if is_useful_button(button, value) {
            apply_buttons_a(buttons, &button.apply(value), press_count + 1, reachable);
        }
    }
}

fn apply_buttons_b(buttons: &[Button], value: &str, reachable: &mut HashSet<u32>) {
    let value = value.parse::<u32>().unwrap();
    if !reachable.insert(value) {
        return;
    }

    for button in buttons {
        if is_useful_button(button, &value.to_string()) {
            let mut res = button.apply(&value.to_string());
            if res.len() > 4 {
                res = value.to_string();
            }
            apply_buttons_b(buttons, &res, reachable);
        }
    }
}

fn solve_a(buttons: &[Button]) -> u32 {
    let mut reachable: HashSet<u32> = HashSet::new();
    reachable.insert(0);
    apply_buttons_a(buttons, "0", 0, &mut reachable);
    reachable.iter().sum::<u32>()
}

fn solve_b(buttons: &[Button]) -> u32 {
    let mut reachable: HashSet<u32> = HashSet::new();
    apply_buttons_b(buttons, "0", &mut reachable);
    reachable.iter().sum::<u32>()
}

fn a() -> io::Result<()> {
    let test = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let parsed = parse_line(test).map_err(io::Error::other)?;
    println!("{parsed:?}");
    let actual = solve_a(&parsed);
    let expected = 4268;
    assert_eq!(actual, expected);

    let lines = read_file("input.txt")?;
    let parsed = parse_line(&lines[0]).map_err(io::Error::other)?;
    let result = solve_a(&parsed);
    println!("{result}");

    Ok(())
}

fn b() -> io::Result<()> {
    let test = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let parsed = parse_line(test).map_err(io::Error::other)?;
    println!("{parsed:?}");
    let actual = solve_b(&parsed);
    let expected = 35_332_647;
    assert_eq!(actual, expected);

    let lines = read_file("input.txt")?;
    let parsed = parse_line(&lines[0]).map_err(io::Error::other)?;
    let result = solve_b(&parsed);
    println!("{result}");

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
