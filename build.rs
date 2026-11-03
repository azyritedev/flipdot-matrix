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
/// - Bitmap fonts must be monospace and this is an assumption. Non-monospaced glyphs will "bleed"
/// into neighbouring glyph data.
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
            panic!("{font_name} height mismatch (only horizontally tiled bitmaps are supported)")
        }
        let mut glyphs = HashMap::new();
        for (x, y, pixel) in img.pixels() {
            let glyph_idx = x as usize / metadata.width;
            let glyph_char = metadata
                .glyph_index
                .chars()
                .nth(glyph_idx)
                .expect("Failed to open char at glyph index");
            let dots_index = x as usize % metadata.width + y as usize * metadata.width;
            let [r, g, b, _] = pixel.0;
            let filled = pixel_filled(r, g, b);
            let dots = glyphs
                .entry(glyph_char)
                .or_insert(vec![false; metadata.width * metadata.height]);
            dots[dots_index] = filled;
        }
        let fallback_glyph = glyphs
            .get(&metadata.fallback)
            .expect("fallback glyph should be defined");
        let fallback_code = glyph_to_code_struct(
            fallback_glyph,
            metadata.width,
            metadata.height,
        );
        code_lines.push(format!(
            r#"mapping.insert("{}", BitmapFont {{ name: "{}", fallback: {}, glyphs: &["#,
            metadata.id, metadata.name, fallback_code
        ));
        let mut glyph_code = glyphs
            .iter()
            .map(|(char, states)| {
                glyph_to_code_pair(*char, states, metadata.width, metadata.height)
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
