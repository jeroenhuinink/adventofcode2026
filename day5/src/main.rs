use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead};

#[derive(Debug)]
enum Button {
    Append(char),
    Multiply(char),
    Divide(char),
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

fn from_str(s: &str) -> Result<Button, Box<dyn Error + Send + Sync>> {
    let num = |n: &str| {
        n.chars()
            .next()
            .filter(|c| n.len() == 1 && c.is_ascii_digit())
            .ok_or_else(|| format!("invalid character in '{s}'"))
    };

    match s {
        "bksp" => return Ok(Button::Bksp),
        "oct" => return Ok(Button::Oct),
        _ => {}
    }

    if let Some((from, to)) = s.split_once("->") {
        Ok(Button::Replace(num(from)?, num(to)?))
    } else if let Some(n) = s.strip_prefix('*') {
        Ok(Button::Multiply(num(n)?))
    } else if let Some(n) = s.strip_prefix('/') {
        Ok(Button::Divide(num(n)?))
    } else if !s.is_empty() {
        Ok(Button::Append(
            s.chars()
                .next()
                .ok_or_else(|| format!("invalid character in '{s}'"))?,
        ))
    } else {
        Err(format!("unknown operation: '{s}'").into())
    }
}

fn parse_line(line: &str) -> Result<Vec<Button>, Box<dyn Error + Send + Sync>> {
    let parts = split_parts(line);
    let buttons: Vec<Button> = parts
        .into_iter()
        .map(|p| from_str(p))
        .collect::<Result<_, _>>()?;
    Ok(buttons)
}

fn apply_button(button: &Button, value: &str) -> String {
    match button {
        Button::Append(c) => {
            if value == "0" {
                c.to_string()
            } else {
                format!("{}{}", value, c)
            }
        }
        Button::Multiply(c) => {
            (value.parse::<u32>().unwrap() * c.to_digit(10).unwrap()).to_string()
        }
        Button::Divide(c) => (value.parse::<u32>().unwrap() / c.to_digit(10).unwrap()).to_string(),
        Button::Replace(from, to) => value.replace(*from, &to.to_string()),
        Button::Oct => format!("{:o}", value.parse::<u32>().unwrap()),
        Button::Bksp => {
            let mut chars = value.chars().collect::<Vec<_>>();
            chars.pop();
            if chars.is_empty() {
                "0".to_string()
            } else {
                chars.into_iter().collect()
            }
        }
    }
}

fn is_useful_button(button: &Button, value: &str) -> bool {
    let res = apply_button(button, value);
    res != "0" || res == value
}

fn apply_buttons_a(
    buttons: &Vec<Button>,
    value: &str,
    press_count: usize,
    reachable: &mut Vec<u32>,
) {
    if press_count == 3 {
        let value = value.parse::<u32>().unwrap();
        if !reachable.contains(&value) {
            reachable.push(value);
        }
        return;
    }
    for button in buttons {
        if is_useful_button(button, value) {
            apply_buttons_a(
                buttons,
                &apply_button(button, value),
                press_count + 1,
                reachable,
            );
        }
    }
}

fn apply_buttons_b(buttons: &Vec<Button>, value: &str, reachable: &mut Vec<u32>) {
    let value = value.parse::<u32>().unwrap();
    if reachable.contains(&value) {
        return;
    }
    reachable.push(value);
    for button in buttons {
        if is_useful_button(button, &value.to_string()) {
            let mut res = apply_button(button, &value.to_string());
            if res.len() > 4 {
                res = value.to_string();
            }
            apply_buttons_b(buttons, &res, reachable);
        }
    }
}

fn solve_a(buttons: &Vec<Button>) -> io::Result<u32> {
    let mut reachable: Vec<u32> = Vec::new();
    reachable.push(0);
    apply_buttons_a(buttons, "0", 0, &mut reachable);
    Ok(reachable.iter().sum::<u32>())
}

fn solve_b(buttons: &Vec<Button>) -> io::Result<u32> {
    let mut reachable: Vec<u32> = Vec::new();
    apply_buttons_b(buttons, "0", &mut reachable);
    Ok(reachable.iter().sum::<u32>())
}

fn a() -> io::Result<()> {
    let test = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let parsed = parse_line(test).map_err(io::Error::other)?;
    println!("{:?}", parsed);
    let actual = solve_a(&parsed)?;
    let expected = 4268;
    assert_eq!(actual, expected);

    let lines = read_file("input.txt")?;
    let parsed = parse_line(&lines[0]).map_err(io::Error::other)?;
    let result = solve_a(&parsed)?;
    println!("{}", result);

    Ok(())
}

fn b() -> io::Result<()> {
    let test = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let parsed = parse_line(test).map_err(io::Error::other)?;
    println!("{:?}", parsed);
    let actual = solve_b(&parsed)?;
    let expected = 35332647;
    assert_eq!(actual, expected);

    let lines = read_file("input.txt")?;
    let parsed = parse_line(&lines[0]).map_err(io::Error::other)?;
    let result = solve_b(&parsed)?;
    println!("{}", result);

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
