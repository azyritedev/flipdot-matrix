mod unicode;
mod svg;

pub use unicode::*;
pub use svg::*;

use crate::matrix::FlipdotMatrix;

pub trait FlipdotRenderer {
    type Output;

    fn render(&self, matrix: FlipdotMatrix) -> Self::Output;
}