use crate::matrix::{FlipdotMatrix, FlipdotState};
use crate::render::{FlipdotRenderer, UnicodeRenderer};

mod matrix;
mod render;

#[tokio::main]
async fn main() {
    let mut matrix = FlipdotMatrix::default();
    matrix.set(0,0, FlipdotState::On);
    matrix.set(111, 15, FlipdotState::On);
    matrix.invert();
    let renderer = UnicodeRenderer::default();
    println!("{} x {}", matrix.width(), matrix.height());
    let output = renderer.render(matrix);
    print!("{output}");
}
