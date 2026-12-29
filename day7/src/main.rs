use std::{collections::HashMap, fs::read_to_string, io};

mod fraction;
mod linear;
mod location_instruction;
mod matrix;
mod point;
mod variable;

use linear::solve_linear;
use location_instruction::{LocationInstruction, parse_lines};
use point::Point;

fn read_file(path: &str) -> std::io::Result<String> {
    read_to_string(path)
}

fn parse_instruction(
    instruction: &LocationInstruction,
    locations: &mut HashMap<String, Point>,
) -> bool {
    match instruction {
        LocationInstruction::At(name, location) => {
            if let None = locations.get(name) {
                let new_location = *location;
                locations.insert(name.to_string(), new_location);
                return true;
            }
        }
        LocationInstruction::From(name, vector, target) => {
            if let Some(location) = locations.get(target) {
                if let None = locations.get(name) {
                    let new_location = *location + *vector;
                    locations.insert(name.to_string(), new_location);
                    return true;
                }
            } else if let Some(location) = locations.get(name) {
                if let None = locations.get(target) {
                    let new_location = *location - *vector;
                    locations.insert(target.to_string(), new_location);
                    return true;
                }
            }
        }
        LocationInstruction::Between(name, target1, target2) => {
            if let (Some(loc1), Some(loc2)) = (locations.get(target1), locations.get(target2)) {
                if let None = locations.get(name) {
                    let new_location = (*loc1 + *loc2) / 2;
                    locations.insert(name.to_string(), new_location);
                    return true;
                }
            } else if let (Some(loc1), Some(loc2)) = (locations.get(name), locations.get(target1)) {
                if let None = locations.get(target2) {
                    let new_location = (*loc1 * 2) - *loc2;
                    locations.insert(target2.to_string(), new_location);
                    return true;
                }
            } else if let (Some(loc1), Some(loc2)) = (locations.get(name), locations.get(target2)) {
                if let None = locations.get(target1) {
                    let new_location = (*loc1 * 2) - *loc2;
                    locations.insert(target1.to_string(), new_location);
                    return true;
                }
            }
        }
    }
    false
}

fn parse_instructions(instructions: &Vec<LocationInstruction>, target: &str) -> Point {
    let mut between_groups: HashMap<(String, String), Vec<&str>> = HashMap::new();
    for item in instructions {
        if let LocationInstruction::Between(name, target1, target2) = item {
            let target1 = target1.to_string();
            let target2 = target2.to_string();
            between_groups
                .entry((target1, target2))
                .or_default()
                .push(name);
        }
    }

    println!("Between Groups: {:?}", between_groups);

    let mut locations: HashMap<String, Point> = HashMap::new();
    let mut progress = true;
    while !locations.contains_key(target) && progress {
        progress = false;
        for instruction in instructions {
            if parse_instruction(instruction, &mut locations) {
                progress = true;
            }
        }
        for names in between_groups.values() {
            for name in names {
                if let Some(&location) = locations.get(*name) {
                    for alias in names {
                        if !locations.contains_key(*alias) {
                            locations.insert(alias.to_string(), location);
                            progress = true;
                        }
                    }
                    break;
                }
            }
        }
    }

    locations[target]
}

fn solve_a(instructions: &Vec<LocationInstruction>, target: &str) -> std::io::Result<Point> {
    let location = parse_instructions(&instructions, target);
    Ok(location)
}

fn solve_b(instructions: &Vec<LocationInstruction>, target: &str) -> std::io::Result<Point> {
    solve_linear(instructions, target)
}

fn a() -> std::io::Result<()> {
    let sample = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    let instructions = parse_lines(sample);
    let actual = solve_a(&instructions, "SHOVEL")?;
    let expected = Point { x: 10185, y: 13797 };
    assert_eq!(actual, expected);

    let lines = read_file("input.txt")?;
    let result = solve_a(&parse_lines(&lines), "SHOVEL")?;
    println!("A: {},{}", result.x, result.y);

    Ok(())
}

fn b() -> io::Result<()> {
    let sample = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    let actual = solve_b(&parse_lines(sample), "SHOVEL")?;
    assert_eq!(actual, Point { x: 10185, y: 13797 });

    let lines = read_file("input.txt")?;
    let shovel = solve_b(&parse_lines(&lines), "SHOVEL")?;
    assert_eq!(shovel, Point { x: 17147, y: 16737 });

    let result = solve_b(&parse_lines(&lines), "X")?;
    println!("B: {},{}", result.x, result.y);

    Ok(())
}

fn main() -> io::Result<()> {
    a()?;
    b()?;
    Ok(())
}
