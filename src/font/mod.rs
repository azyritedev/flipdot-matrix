//! # Font Handling
//!
//! Fonts handle the conversion of arbitrary text input into their dot-based representations on a
//! [`FlipdotMatrix`]. Currently, fonts are **baked into the binary** and are thus always `&'static`,
//! a future update may allow for dynamic font loading.
//!
//! [`FlipdotMatrix`]: crate::FlipdotMatrix
use crate::matrix::{FlipdotContainer, FlipdotState};
use std::collections::HashMap;

/// A single glyph as part of a font. Each glyph has its own defined height and width in dots; thus
/// a font does not need to be monospaced.
///
/// A single [`FontGlyph`] represents one character.
#[derive(Debug, Clone, Copy)]
pub struct FontGlyph {
    dots: &'static [FlipdotState],
    /// Width of the glyph in dots, i.e. the size of one row
    width: usize,
    /// Height of the glyph in dots
    height: usize,
}

impl FlipdotContainer for FontGlyph {
    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }

    fn dots_ref(&self) -> &[FlipdotState] {
        self.dots
    }
}

/// A bitmap font made up of [`FontGlyph`]s, mapping these glyphs to characters.
#[derive(Debug, Clone, Copy)]
pub struct BitmapFont {
    name: &'static str,
    glyphs: &'static [(char, FontGlyph)],
    /// Glyph to display if a character cannot be found
    fallback: FontGlyph,
}

impl BitmapFont {
    pub fn get_char(&self, char: char) -> &FontGlyph {
        self.glyphs
            .iter()
            .find(|(c, _)| *c == char)
            .map(|(_, g)| g)
            .unwrap_or(&self.fallback)
    }
}

/// A collection of fonts
///
/// This struct is basically a singleton, an instance of this exists in the [`fonts::loader`]
/// for the rest of the program to read from. It is created via codegen in `build.rs`.
///
/// [`fonts::loader`]: loader
#[derive(Debug)]
pub struct FontRepo {
    mapping: HashMap<&'static str, BitmapFont>,
}

// TODO: WIP
impl FontRepo {
    pub fn get_font(&self, font_id: &str) -> Option<&BitmapFont> {
        self.mapping.get(font_id)
    }
}

/// Fonts baked into the binary from build time.
pub mod loader {
    include!(concat!(env!("OUT_DIR"), "/fonts.rs"));
}
