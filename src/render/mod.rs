mod unicode;

pub use unicode::*;

use crate::matrix::FlipdotMatrix;

pub trait FlipdotRenderer {
    type Output;

    fn render(&self, matrix: FlipdotMatrix) -> Self::Output;
}