use crate::matrix::{FlipdotContainer, FlipdotMatrix, FlipdotState};
use crate::render::FlipdotRenderer;

/// Render a [`FlipdotMatrix`] into Unicode Braille characters (reference impl)
///
/// Testing and reference purposes only; this is a pretty ugly display
pub struct UnicodeRenderer {}

impl UnicodeRenderer {
    /// Offset for braille
    const UNICODE_OFFSET: u32 = 0x2800;

    /// Braille value order, left to right, top to bottom
    /// See [Braille Patterns](https://en.wikipedia.org/wiki/Braille_Patterns#Character_numbering_and_encoding)
    const ITER_ORDER: [u32; 8] = [0x1, 0x8, 0x2, 0x10, 0x4, 0x20, 0x40, 0x80];
}

impl Default for UnicodeRenderer {
    fn default() -> Self {
        Self {}
    }
}

impl FlipdotRenderer for UnicodeRenderer {
    type Output = String;
    fn render(&self, matrix: FlipdotMatrix) -> Self::Output {
        // box-drawing characters
        // see https://www.unicode.org/Public/18.0.0/charts/PDF/U2500.pdf
        let mut string = "\u{2554}".to_string();

        let blocks_across = matrix.width() / 2;
        string.push_str(
            (0..blocks_across+2)
                .map(|_| "\u{2550}")
                .collect::<String>()
                .as_ref(),
        );
        string.push_str("\u{2557}\n\u{2551} ");
        let mut block_counter = 0;
        for block in matrix.iter_by_block(2, 4) {
            if block_counter % blocks_across == 0 && block_counter !=0 {
                string.push_str(" \u{2551}\n\u{2551} ");
            }
            let mut char_val = Self::UNICODE_OFFSET;
            for (state, val) in block.iter().zip(Self::ITER_ORDER.iter()) {
                if state == FlipdotState::On {
                    char_val += val;
                }
            }
            string.push(char::from_u32(char_val).expect("Invalid braille character!"));
            block_counter += 1;
        }
        string.push_str(" \u{2551}\n\u{255A}");
        string.push_str(
            (0..blocks_across+2)
                .map(|_| "\u{2550}")
                .collect::<String>()
                .as_ref()
        );
        string.push('\u{255D}');

        string
    }
}
