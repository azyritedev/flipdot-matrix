use image;
use image::GenericImageView;
use itertools::Itertools;
use serde::Deserialize;
use std::{collections::HashMap, env, fs, io::Write, path::PathBuf};
use toml;

/// Code generation for baking bitmap fonts into the final binary. Included in the fonts::loader
/// module
///
/// # Panics
/// - Will panic if any font is incorrect (e.g. missing glyph, incorrect size etc.)
///
/// # Other Errors
/// - Bitmap fonts may be non-monospaced, but each glyph in the BMP file must be a set size. Overrides
/// can be set which involves discarding the extra whitespace around the specified glyphs. Thus, glyphs
/// can only be *smaller* than the prevailing size, never bigger. Fixing this is a TODO
fn main() {
    // ADD FONTS HERE (name only, no file ext.)
    // fonts not in this vec will not make it into the binary
    let fonts = vec!["mie_9x13_i"];

    let mut code_lines: Vec<String> = vec![];
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let mut fonts_rs =
        fs::File::create(out_dir.join("fonts.rs")).expect("Failed to create fonts.rs file");

    let fonts_dir = root.join("fonts");

    code_lines.append(&mut vec![
        "// WARNING: Generated code from build.rs script. Do not modify by hand!".to_string(),
        "// Changes liable to be overwritten on next build!".to_string(),
        "".to_string(),
        "use std::sync::LazyLock;".to_string(),
        "use crate::font::*;".to_string(),
        "use crate::matrix::FlipdotState;".to_string(),
        format!("pub static FONT_REPO: LazyLock<FontRepo> = LazyLock::new(|| {{"),
        "let mut mapping = HashMap::new();".to_string(),
    ]);

    for font_name in fonts {
        let metadata_file = fs::read_to_string(fonts_dir.join(format!("{font_name}.toml")))
            .expect(&format!("Failed to read metadata for font {font_name}"));
        let bmp_file = fs::read(fonts_dir.join(format!("{font_name}.bmp")))
            .expect(&format!("Failed to read bitmap for font {font_name}"));

        let metadata: FontMetadata =
            toml::from_str(&metadata_file).expect("Failed to parse font metadata");
        if metadata.version != "0.1" {
            panic!("{font_name} version mismatch")
        }
        let img = image::load_from_memory(&bmp_file).expect("Failed to load font bitmap");
        if img.height() != metadata.height as u32 {
            // TODO: non-monospace in height
            panic!("{font_name} height mismatch (only horizontally tiled bitmaps are supported)")
        }
        let mut glyphs = HashMap::new();
        let img_h = img.height();
        let img_w = img.width();
        // iterate image by "blocks" which are the size of each glyph
        // non-monospace glyphs still occupy the same amount of space as monospace glyphs but the
        // extra space is skipped over
        let img_iter = (0..img_h).step_by(metadata.height).flat_map(move |y| {
            (0..img_w).step_by(metadata.width).map(move |x| {
                (x, y)
            })
        });
        for (start_x, start_y) in img_iter {
            // per glyph
            let view = img.view(start_x, start_y, metadata.width as u32, metadata.height as u32);

            let glyph_idx = start_x as usize / metadata.width;
            let glyph_char = metadata
                .glyph_index
                .chars()
                .nth(glyph_idx)
                .expect(&format!("Failed to open char at glyph index {glyph_idx} for ({start_x},{start_y})"));
            let override_metadata = metadata.overrides.iter().find(|o| o.glyph == glyph_char);
            let width = override_metadata.map(|o| o.width).unwrap_or(metadata.width);
            let height = override_metadata.map(|o| o.height).unwrap_or(metadata.height);
            let glyph_entry = glyphs
                .entry(glyph_char)
                .or_insert(IntermediateGlyph {
                    dots: vec![false; width * height],
                    width, height
                });

            // per pixel
            for (rel_x, rel_y, pixel) in view.pixels() {
                let [r, g, b, _] = pixel.0;
                let filled = pixel_filled(r, g, b);
                // if pixel is out of the range of the glyph (i.e. non-monospaced glyph), keep
                // skipping until the next row is encountered
                if rel_x >= width as u32 || rel_y >= height as u32 {
                    continue;
                }
                let dots_idx = rel_x as usize + rel_y as usize * width;
                glyph_entry.dots[dots_idx] = filled;
            }
        }
        let fallback_glyph = glyphs
            .get(&metadata.fallback)
            .expect("fallback glyph should be defined");
        let fallback_code = glyph_to_code_struct(
            fallback_glyph.dots.as_ref(),
            fallback_glyph.width,
            fallback_glyph.height,
        );
        code_lines.push(format!(
            r#"mapping.insert("{}", BitmapFont {{ name: "{}", fallback: {}, glyphs: &["#,
            metadata.id, metadata.name, fallback_code
        ));
        let mut glyph_code = glyphs
            .iter()
            .map(|(char, glyph)| {
                glyph_to_code_pair(*char, glyph.dots.as_ref(), glyph.width, glyph.height)
            })
            .collect();
        code_lines.append(&mut glyph_code);
        code_lines.push("]});".to_string());
    }

    code_lines.append(&mut vec![
        format!("FontRepo {{"),
        "mapping".to_string(),
        format!("}}"),
        format!("}});"),
    ]);
    println!("cargo::warning={}", out_dir.display());
    fonts_rs
        .write(code_lines.join("\n").as_ref())
        .expect("Failed to write fonts.rs file");
}

#[derive(Debug, Deserialize)]
struct FontMetadata {
    version: String,
    id: String,
    name: String,
    fallback: char,
    glyph_index: String,
    width: usize,
    height: usize,
    #[serde(default)]
    overrides: Vec<GlyphOverride>
}

#[derive(Debug, Deserialize)]
struct GlyphOverride {
    glyph: char,
    width: usize,
    height: usize,
}

#[derive(Debug)]
struct IntermediateGlyph {
    pub dots: Vec<bool>,
    pub width: usize,
    pub height: usize,
}

fn pixel_filled(r: u8, g: u8, b: u8) -> bool {
    // is pixel not fully white
    !(r == 255 && g == 255 && b == 255)
}

fn glyph_to_code_pair(char: char, states: &Vec<bool>, width: usize, height: usize) -> String {
    let font_glyph = glyph_to_code_struct(states, width, height);
    format!("('{char}', {font_glyph}),")
}

fn glyph_to_code_struct(states: &Vec<bool>, width: usize, height: usize) -> String {
    let states_code = states
        .iter()
        .map(|state| {
            if *state {
                "FlipdotState::On"
            } else {
                "FlipdotState::Off"
            }
        })
        .join(", ");
    format!(
        r#"
                    FontGlyph {{
                        dots: &[
                            {}
                        ],
                        width: {},
                        height: {}
                    }}
                "#,
        states_code, width, height
    )
}
