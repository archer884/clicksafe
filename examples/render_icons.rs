//! Writes the app bundle's icon PNGs to `assets/icons/`, drawn by the same
//! code as the in-app icons. Rerun after changing `src/art.rs`:
//!
//!     cargo run --example render_icons
//!
//! With an output directory argument, also writes previews of the menu bar
//! glyph (idle and lit) there, enlarged, for looking at the artwork.

#[path = "../src/art.rs"]
mod art;

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

/// (file name, pixel size): the sizes cargo-bundle turns into a macOS .icns.
const APP_ICONS: &[(&str, u32)] = &[
    ("32x32.png", 32),
    ("32x32@2x.png", 64),
    ("128x128.png", 128),
    ("128x128@2x.png", 256),
    ("256x256.png", 256),
    ("256x256@2x.png", 512),
    ("512x512.png", 512),
    ("512x512@2x.png", 1024),
];

fn write_png(path: &Path, size: u32, rgba: &[u8]) {
    let file = BufWriter::new(File::create(path).expect("create png"));
    let mut encoder = png::Encoder::new(file, size, size);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("png header");
    writer.write_image_data(rgba).expect("png data");
}

fn main() {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
    std::fs::create_dir_all(&out).expect("create assets/icons");
    for &(name, size) in APP_ICONS {
        write_png(&out.join(name), size, &art::app_icon(size));
        println!("wrote assets/icons/{name}");
    }

    if let Some(preview_dir) = std::env::args().nth(1) {
        let dir = Path::new(&preview_dir);
        for (name, lit) in [("tray-idle.png", false), ("tray-lit.png", true)] {
            // Dark glyph on white, enlarged, so it's easy to inspect.
            let size = 256;
            let glyph = art::tray_glyph(size, [0, 0, 0], lit);
            let mut on_white = vec![255; glyph.len()];
            for (px, g) in on_white.chunks_mut(4).zip(glyph.chunks(4)) {
                let a = g[3] as u32;
                for c in &mut px[..3] {
                    *c = (255 * (255 - a) / 255) as u8;
                }
            }
            write_png(&dir.join(name), size, &on_white);
            println!("wrote {}", dir.join(name).display());
        }
    }
}
