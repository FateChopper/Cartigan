//! The folders, cartridges, icons and frames of R370, as pictures and flat planes in space.
//!
//! `skin/run.js` photographs every part of R370's interface by itself and writes down where it
//! stands. Drawing the same planes with the same camera gives the same object.

use crate::geometry::Mat4;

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub name: &'static str,
    /// Column-major, from the plane to the object.
    pub at: [f32; 16],
    pub size: (f32, f32),
    /// Only visible from its front.
    pub cull: bool,
    /// `None` where something else goes, such as a cover.
    pub picture: Option<Picture>,
    /// For the front of a solid part.
    pub mould: Option<Mould>,
}

/// The body behind a front with round corners, down to its back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mould {
    pub radius: f32,
    pub depth: f32,
    /// What goes around it, from the front to the back.
    pub rim: Picture,
}

impl Plane {
    pub fn matrix(&self) -> Mat4 {
        Mat4(self.at)
    }
}

/// Where a game's print goes on its front, as left, top, width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Label {
    pub area: [f32; 4],
    /// Height of the strip with the system's name.
    pub strip: f32,
    pub cover: [f32; 4],
    pub gloss: Picture,
}

/// An object made of planes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub size: (f32, f32),
    /// The point it turns around.
    pub origin: [f32; 2],
    pub label: Option<Label>,
    pub planes: &'static [Plane],
}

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
    use crate::skin_data::{ADVANCE, DISC, DS, FOLIO, PAGES, STANDARD, SWITCH, TILE};

    #[test]
    fn every_plane_shows_a_part_of_a_page() {
        let heights: Vec<u32> = (0..PAGES.len()).map(|index| page(index).height).collect();
        for shape in [FOLIO, STANDARD, SWITCH, ADVANCE, DS, DISC, TILE] {
            for plane in shape.planes {
                let rim = plane.mould.map(|mould| mould.rim);
                for picture in plane.picture.into_iter().chain(rim) {
                    let [left, top, right, bottom] = picture.uv;
                    assert!(left <= right && top <= bottom, "{}", plane.name);
                    assert!(right <= PAGE_WIDTH as f32, "{}", plane.name);
                    assert!(
                        bottom + picture.mask <= heights[picture.page] as f32,
                        "{}",
                        plane.name
                    );
                }
            }
        }
        assert!(
            TILE.planes.iter().flat_map(|p| p.picture).all(|p| p.page < crate::skin_data::UPPER)
        );
    }
}
