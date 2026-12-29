use std::io;

use crate::fraction::Fraction;
use crate::location_instruction::LocationInstruction;
use crate::matrix::{Matrix, Row};
use crate::point::Point;
use crate::variable::Variable;

fn build_matrix(instructions: &[LocationInstruction], variable: &Variable) -> Matrix {
    let column = |name: &str| {
        variable
            .column(name)
            .expect("Variable::new registers every name in the instructions")
    };
    let one = Fraction::int(1);
    let minus_one = Fraction::int(-1);

    let rows = instructions
        .iter()
        .map(|instruction| match instruction {
            // Y = p
            LocationInstruction::At(name, p) => {
                let mut row = Row::new(p.x as i128, p.y as i128);
                row.add_coeff(column(name), one);
                row
            }
            // Y - T = d
            LocationInstruction::From(name, d, target) => {
                let mut row = Row::new(d.x as i128, d.y as i128);
                row.add_coeff(column(name), one);
                row.add_coeff(column(target), minus_one);
                row
            }
            // 2Z - A - B = 0
            LocationInstruction::Between(name, target1, target2) => {
                let mut row = Row::new(0, 0);
                row.add_coeff(column(name), Fraction::int(2));
                row.add_coeff(column(target1), minus_one);
                row.add_coeff(column(target2), minus_one);
                row
            }
        })
        .collect();

    Matrix::new(rows, variable.len())
}

fn to_coordinate(value: Fraction) -> io::Result<i32> {
    let integer = value
        .to_integer()
        .ok_or_else(|| io::Error::other(format!("coordinate is not an integer: {value}")))?;
    i32::try_from(integer).map_err(io::Error::other)
}

pub fn solve_linear(instructions: &[LocationInstruction], target: &str) -> io::Result<Point> {
    let variable = Variable::new(instructions);
    let column = variable
        .column(target)
        .ok_or_else(|| io::Error::other(format!("{target} is not mentioned")))?;

    let mut matrix = build_matrix(instructions, &variable);
    matrix.reduce().map_err(io::Error::other)?;

    let (x, y) = matrix
        .value_of(column)
        .ok_or_else(|| io::Error::other(format!("{target} is not uniquely determined")))?;

    Ok(Point {
        x: to_coordinate(x)?,
        y: to_coordinate(y)?,
    })
}
