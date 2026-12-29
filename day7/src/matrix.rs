use std::collections::BTreeMap;

use crate::fraction::Fraction;

// Sparse row: only nonzero coefficients are stored, keyed by column.
// Every row has two right-hand sides, one for x and one for y.
#[derive(Debug, Clone)]
pub struct Row {
    coeffs: BTreeMap<usize, Fraction>,
    rhs_x: Fraction,
    rhs_y: Fraction,
}

impl Row {
    pub fn new(rhs_x: i128, rhs_y: i128) -> Self {
        Row {
            coeffs: BTreeMap::new(),
            rhs_x: Fraction::int(rhs_x),
            rhs_y: Fraction::int(rhs_y),
        }
    }

    pub fn add_coeff(&mut self, column: usize, value: Fraction) {
        let sum = self
            .coeffs
            .get(&column)
            .copied()
            .unwrap_or(Fraction::int(0))
            + value;
        if sum.is_zero() {
            self.coeffs.remove(&column);
        } else {
            self.coeffs.insert(column, sum);
        }
    }

    fn divide(&mut self, divisor: Fraction) {
        for value in self.coeffs.values_mut() {
            *value = *value / divisor;
        }
        self.rhs_x = self.rhs_x / divisor;
        self.rhs_y = self.rhs_y / divisor;
    }

    // self -= factor * other
    fn subtract_scaled(&mut self, factor: Fraction, other: &Row) {
        for (&column, &value) in &other.coeffs {
            self.add_coeff(column, -(factor * value));
        }
        self.rhs_x = self.rhs_x - factor * other.rhs_x;
        self.rhs_y = self.rhs_y - factor * other.rhs_y;
    }

    fn is_contradiction(&self) -> bool {
        self.coeffs.is_empty() && !(self.rhs_x.is_zero() && self.rhs_y.is_zero())
    }
}

/// The equations contradict each other (a row reduced to `0 = c` with `c != 0`).
#[derive(Debug)]
pub struct Inconsistent;

impl std::fmt::Display for Inconsistent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "equations are inconsistent")
    }
}

impl std::error::Error for Inconsistent {}

pub struct Matrix {
    rows: Vec<Row>,
    // For each column, the row that has its pivot there (filled in by `reduce`).
    pivot_row_of: Vec<Option<usize>>,
}

impl Matrix {
    pub fn new(rows: Vec<Row>, columns: usize) -> Self {
        Matrix {
            rows,
            pivot_row_of: vec![None; columns],
        }
    }

    /// Gauss-Jordan elimination to reduced row echelon form.
    pub fn reduce(&mut self) -> Result<(), Inconsistent> {
        let mut used = vec![false; self.rows.len()];

        for column in 0..self.pivot_row_of.len() {
            let Some(p) = (0..self.rows.len())
                .find(|&i| !used[i] && self.rows[i].coeffs.contains_key(&column))
            else {
                continue;
            };
            used[p] = true;
            self.pivot_row_of[column] = Some(p);

            let pivot_value = self.rows[p].coeffs[&column];
            self.rows[p].divide(pivot_value);
            let pivot = self.rows[p].clone();

            for (i, row) in self.rows.iter_mut().enumerate() {
                if i != p
                    && let Some(&factor) = row.coeffs.get(&column)
                {
                    row.subtract_scaled(factor, &pivot);
                }
            }
        }

        if self.rows.iter().any(Row::is_contradiction) {
            return Err(Inconsistent);
        }
        Ok(())
    }

    /// The (x, y) value of a column after `reduce`, or `None` if it is not uniquely determined.
    pub fn value_of(&self, column: usize) -> Option<(Fraction, Fraction)> {
        let row = &self.rows[self.pivot_row_of[column]?];
        (row.coeffs.len() == 1).then_some((row.rhs_x, row.rhs_y))
    }
}
