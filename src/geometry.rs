use std::{fmt::Display, ops::Add};

use crate::{bn::BigNum, elem::Elem, maths::Group};

pub trait Point: PartialEq + Eq {
    type Elem;
    fn x(&self) -> &Self::Elem;
    fn y(&self) -> &Self::Elem;
}

// Todo evaluate
// pub trait Point<G: Group> {
//     fn x(&self) -> G::Elem;
//     fn y(&self) -> G::Elem;
// }

#[derive(PartialEq, Eq)]
pub struct PointRef<'a>(pub &'a BigNum, pub &'a BigNum);

impl<'a> From<(&'a BigNum, &'a BigNum)> for PointRef<'a> {
    fn from(value: (&'a BigNum, &'a BigNum)) -> Self {
        PointRef(value.0, value.1)
    }
}

impl Point for PointRef<'_> {
    type Elem = BigNum;

    fn x(&self) -> &BigNum {
        &self.0
    }

    fn y(&self) -> &BigNum {
        &self.1
    }
}

impl Display for PointRef<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(x: {} y: {})", self.0, self.1)
    }
}

#[derive(Clone)]
pub struct GroupPoint<'g, G: Group> {
    // group: &'g G,
    x: Elem<'g, G>,
    y: Elem<'g, G>,
}

impl<'g, G: Group> GroupPoint<'g, G> {
    pub fn new<T: Into<G::Elem>>(group: &'g G, x: T, y: T) -> GroupPoint<'g, G> {
        GroupPoint {
            /* group, */ x: Elem::new(x.into(), group),
            y: Elem::new(y.into(), group),
        }
    }
}

impl<'g, G: Group> From<(Elem<'g, G>, Elem<'g, G>)> for GroupPoint<'g, G> {
    fn from(value: (Elem<'g, G>, Elem<'g, G>)) -> Self {
        GroupPoint {
            x: value.0,
            y: value.1,
        }
    }
}

impl<'g, G: Group> PartialEq<GroupPoint<'g, G>> for GroupPoint<'g, G> {
    fn eq(&self, other: &GroupPoint<'g, G>) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl<'g, G: Group> Eq for GroupPoint<'g, G> {}

impl<'g, G: Group> Point for GroupPoint<'g, G> {
    type Elem = Elem<'g, G>;

    fn x(&self) -> &Self::Elem {
        &self.x
    }

    fn y(&self) -> &Self::Elem {
        &self.y
    }
}

impl<'g, G: Group> Add<&GroupPoint<'g, G>> for GroupPoint<'g, G> {
    type Output = GroupPoint<'g, G>;

    fn add(self, rhs: &GroupPoint<'g, G>) -> Self::Output {
        GroupPoint {
            x: self.x() + rhs.x(),
            y: self.y() + rhs.y()
        }
    }
}

impl<'g, G: Group> AsRef<GroupPoint<'g, G>> for GroupPoint<'g, G> {
    fn as_ref(&self) -> &GroupPoint<'g, G> {
        self
    }
}

impl<'g, G: Group + Clone> From<&GroupPoint<'g, G>> for GroupPoint<'g, G> {
    fn from(value: &GroupPoint<'g, G>) -> Self {
        value.clone()
    }
}
