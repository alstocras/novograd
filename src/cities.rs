use crate::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct City {
    pub location: AxialCoord,
    pub size: usize,
}
