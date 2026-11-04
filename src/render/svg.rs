use std::sync::LazyLock;
use crate::matrix::{FlipdotContainer, FlipdotMatrix, FlipdotState};
use crate::render::FlipdotRenderer;
use resvg::tiny_skia;
use resvg::usvg;

use resvg::tiny_skia::Pixmap;

static ON_DOT_SVG: LazyLock<usvg::Tree> = LazyLock::new(|| {
    let file = include_bytes!("../../render/dot_on.svg");
    usvg::Tree::from_data(file, &Default::default()).expect("dot_on.svg was invalid!")
});
static OFF_DOT_SVG: LazyLock<usvg::Tree> = LazyLock::new(|| {
    let file = include_bytes!("../../render/dot_off.svg");
    usvg::Tree::from_data(file, &Default::default()).expect("dot_off.svg was invalid!")
});


/// Render a [`FlipdotMatrix`] into an image by tiling SVGs
pub struct SvgRenderer {}

impl SvgRenderer {
    const DOT_HEIGHT_PX: u32 = 16;
    const DOT_WIDTH_PX: u32 = 16;

    // Scaling factors that are too large will reduce visual fidelity
    const SCALING_FACTOR: f32 = 1.0;
}

impl Default for SvgRenderer {
    fn default() -> Self {
        Self {}
    }
}

impl FlipdotRenderer for SvgRenderer {
    type Output = Vec<u8>;

    fn render(&self, matrix: FlipdotMatrix) -> Self::Output {
        let width = ((Self::DOT_WIDTH_PX * matrix.width() as u32) as f32 * Self::SCALING_FACTOR).ceil() as u32;
        let height = ((Self::DOT_HEIGHT_PX * matrix.height() as u32) as f32 * Self::SCALING_FACTOR).ceil() as u32;
        let mut pixmap_ro = Pixmap::new(width, height).unwrap();
        let mut pixmap = pixmap_ro.as_mut();
        // pure black background
        pixmap.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 0));

        for (dy, row) in matrix.iter_by_rows().enumerate() {
            for (dx, dot) in row.iter().enumerate() {
                let transform = tiny_skia::Transform {
                    sx: Self::SCALING_FACTOR,
                    sy: Self::SCALING_FACTOR,
                    tx: dx as f32 * Self::DOT_WIDTH_PX as f32 * Self::SCALING_FACTOR,
                    ty: dy as f32 * Self::DOT_HEIGHT_PX as f32 * Self::SCALING_FACTOR,
                        ..Default::default()
                };
                let svg = if *dot == FlipdotState::On {
                    &*ON_DOT_SVG
                } else {
                    &*OFF_DOT_SVG
                };
                resvg::render(svg, transform, &mut pixmap);
            }
        }

        pixmap_ro.encode_png().expect("this would be bad if it panicked haha")
    }
}
