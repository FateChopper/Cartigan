//! The folders, records, icons and frames of R370, as pictures.
//!
//! `skin/run.js` photographs every part of R370's interface by itself and packs them into pages.

/// A piece of a skin page, in pixels. Skin pages hold premultiplied colors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Picture {
    pub page: usize,
    /// Left, top, right and bottom.
    pub uv: [f32; 4],
    /// For a part that takes a color: how far below the picture its outline is. The picture then
    /// holds the light in its color channels, and in alpha how much of the color shows.
    pub mask: f32,
}

/// A flat picture. It reaches beyond the part it belongs to, for example with its shadow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    pub picture: Picture,
    /// Offset from the corner of the part, then width and height, in R370's pixels.
    pub at: [f32; 4],
}

/// The space that a piece takes up, and the point it turns around, in R370's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub size: (f32, f32),
    pub origin: [f32; 2],
}

/// The large folder.
pub const FOLIO: Shape = Shape { size: (292.5469, 198.5938), origin: [146.273, 99.2969] };
/// Every cartridge and disc.
pub const CART: Shape = Shape { size: (213.5469, 237.0313), origin: [106.773, 118.516] };

/// Width of every skin page. The heights differ.
pub const PAGE_WIDTH: u32 = 2048;

#[derive(Debug, Clone)]
pub struct Page {
    pub height: u32,
    /// Premultiplied RGBA.
    pub pixels: Vec<u8>,
}

/// Unpacks a skin page.
pub fn page(index: usize) -> Page {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(crate::skin_data::PAGES[index]));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().expect("a bundled page is valid");
    let mut pixels = vec![0; reader.output_buffer_size().expect("a page fits in memory")];
    let info = reader.next_frame(&mut pixels).expect("a bundled page is valid");
    Page { height: info.height, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skin_data::{BRAND, FOLDER_BACK, PAGES, RECORD, SLEEVE_BACK};

    #[test]
    fn pictures_lie_on_their_pages() {
        let pages: Vec<Page> = (0..PAGES.len()).map(page).collect();
        for page in &pages {
            assert_eq!(page.pixels.len(), (PAGE_WIDTH * page.height * 4) as usize);
        }
        for skin in [BRAND, FOLDER_BACK, RECORD, SLEEVE_BACK] {
            let [left, top, right, bottom] = skin.picture.uv;
            assert!(left < right && top < bottom && right <= PAGE_WIDTH as f32);
            assert!(bottom + skin.picture.mask <= pages[skin.picture.page].height as f32);
        }
    }
}
