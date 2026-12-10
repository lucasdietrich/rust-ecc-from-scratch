use std::fmt::Display;

use crate::bn::BigNum;

pub struct Point(pub BigNum, pub BigNum);

impl Point {
    pub fn x(&self) -> &BigNum {
        &self.0
    }

    pub fn y(&self) -> &BigNum {
        &self.1
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "x: {} y: {}", self.0, self.1)
    }
}
