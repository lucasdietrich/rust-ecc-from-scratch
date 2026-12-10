use std::fmt::Display;

use crate::bn::BigNum;

pub struct Point<'a>(pub &'a BigNum, pub &'a BigNum);

impl<'a> From<(&'a BigNum, &'a BigNum)> for Point<'a> {
    fn from(value: (&'a BigNum, &'a BigNum)) -> Self {
        Point(value.0, value.1)
    }
}

impl Point<'_> {
    pub fn x(&self) -> &BigNum {
        &self.0
    }

    pub fn y(&self) -> &BigNum {
        &self.1
    }
}

impl Display for Point<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(x: {} y: {})", self.0, self.1)
    }
}
