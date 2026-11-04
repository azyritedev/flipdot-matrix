use crate::matrix::{FlipdotContainer, FlipdotContainerMut, FlipdotMatrix};
use crate::render::{FlipdotRenderer, SvgRenderer};

pub mod font;
pub mod matrix;
mod render;

#[tokio::main]
async fn main() {
    let fonts = &*font::loader::FONT_REPO;
    let font = fonts.get_font("mie_9x13_i").expect("font not found");
    let mut matrix = FlipdotMatrix::default();
    matrix.write_text(1, 1, font, "52");
    // matrix.invert();
    let renderer = SvgRenderer::default();
    println!("{} x {}", matrix.width(), matrix.height());
    let output = renderer.render(matrix);
    std::fs::write("./out.png", output).expect("failed to write png");
}
