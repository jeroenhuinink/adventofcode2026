use std::str::FromStr;

use crate::point::Point;

#[derive(Debug, Clone)]
pub enum LocationInstruction {
    At(String, Point),
    From(String, Point, String),
    Between(String, String, String),
}

impl FromStr for LocationInstruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, instruction) = s.split_once(" is ").unwrap_or((s, ""));
        let name = name.trim().to_string();

        if let Some(coords) = instruction
            .strip_prefix("at")
            .and_then(|s| s.split_once(','))
        {
            let x = coords.0.trim().parse::<i32>().unwrap_or(0);
            let y = coords.1.trim().parse::<i32>().unwrap_or(0);

            Ok(LocationInstruction::At(name, Point { x, y }))
        } else if let Some((rest, target)) = instruction.split_once("from") {
            let target = target.trim().to_string();
            let (x, y) = rest.trim().split_once(',').unwrap_or(("0", "0"));
            let x = x.parse::<i32>().unwrap_or(0);
            let y = y.parse::<i32>().unwrap_or(0);

            Ok(LocationInstruction::From(name, Point { x, y }, target))
        } else if let Some((target1, target2)) = instruction
            .strip_prefix("between")
            .and_then(|s| s.split_once("and"))
        {
            let mut targets = [target1.trim().to_string(), target2.trim().to_string()];
            targets.sort();
            let [target1, target2] = targets;

            Ok(LocationInstruction::Between(name, target1, target2))
        } else {
            Err(())
        }
    }
}

pub fn parse_lines(input: &str) -> Vec<LocationInstruction> {
    let mut instructions: Vec<LocationInstruction> = Vec::new();
    for line in input.lines() {
        instructions.push(line.parse::<LocationInstruction>().unwrap());
    }
    instructions
}
