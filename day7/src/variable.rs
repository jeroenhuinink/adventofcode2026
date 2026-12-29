use std::collections::HashMap;

use crate::location_instruction::LocationInstruction;

/// Assigns every location name a column number in the equation matrix.
pub struct Variable {
    index: HashMap<String, usize>,
    names: Vec<String>,
}

impl Variable {
    pub fn new(instructions: &[LocationInstruction]) -> Self {
        let mut variable = Variable {
            index: HashMap::new(),
            names: Vec::new(),
        };
        for instruction in instructions {
            match instruction {
                LocationInstruction::At(name, _) => variable.add(name),
                LocationInstruction::From(name, _, target) => {
                    variable.add(name);
                    variable.add(target);
                }
                LocationInstruction::Between(name, target1, target2) => {
                    variable.add(name);
                    variable.add(target1);
                    variable.add(target2);
                }
            }
        }
        variable
    }

    fn add(&mut self, name: &str) {
        if !self.index.contains_key(name) {
            self.index.insert(name.to_string(), self.names.len());
            self.names.push(name.to_string());
        }
    }

    pub fn column(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }
}
