//! Keep the two recovery writes without repeating a whole folder on a single frame.

use cartigan_ui::paint::{LAYER_ART, LAYER_GLYPHS, LAYER_PICTURE, PICTURES, Upload};
use glow::HasContext;

/// Frames after which everything that was sent is sent again. A graphics driver can lose what
/// comes with a heavy frame, and without this a letter or a cover would be missing until the app
/// starts again.
pub(super) const AGAIN: [u32; 2] = [1, 9];
/// The same for a skin page, once the page has calmed down.
const SKIN_AGAIN: u32 = 24;

/// How many frames a picture may wait to be sent again while new ones come.
const PATIENCE: u32 = 12;

/// What is still to be sent again, and how many frames ago it was sent first.
struct Sent {
    upload: Upload,
    frames: u32,
    next: usize,
}

/// The texture that an upload goes to, and its place there.
fn place(upload: &Upload) -> (usize, [u32; 4]) {
    match upload {
        Upload::Glyph { x, y, w, h, .. } => (LAYER_GLYPHS, [*x, *y, *w, *h]),
        Upload::Art { x, y, image } => (LAYER_ART, [*x, *y, image.width, image.height]),
        Upload::Picture { slot, .. } => (LAYER_PICTURE + slot, [0, 0, 1, 1]),
        Upload::Skin(page) => (*page, [0, 0, 1, 1]),
    }
}

/// Whether one takes the place of the other, at least in part.
fn over(a: &Upload, b: &Upload) -> bool {
    let ((layer, [x, y, w, h]), (other, [left, top, wide, high])) = (place(a), place(b));
    layer == other && x < left + wide && left < x + w && y < top + high && top < y + h
}

/// A one-pixel replacement frees a slot. Send it without waiting behind real pictures.
pub(super) fn is_picture(item: &Upload) -> bool {
    matches!(item, Upload::Picture { image, .. } if image.pixels.len() > 4)
}

/// Whether sending it takes long enough that a frame should have only one of these again.
fn is_heavy(item: &Upload) -> bool {
    is_picture(item) || matches!(item, Upload::Art { .. })
}

/// A mesh that goes out again later, like every picture.
pub(super) struct Echo {
    pub vao: glow::VertexArray,
    /// For the corners and for the triangles, and what is in them.
    pub buffers: [glow::Buffer; 2],
    pub corners: Vec<u8>,
    pub triangles: Vec<u8>,
    /// Frames since it was sent first.
    pub frames: u32,
}

impl Echo {
    /// Makes the buffers of a mesh and sends it.
    ///
    /// # Safety
    /// The context must be current. It leaves the new array of vertices bound, with the corners.
    pub unsafe fn new(
        gl: &glow::Context,
        corners: Vec<u8>,
        triangles: Vec<u8>,
    ) -> Result<Self, String> {
        unsafe {
            let vao = gl.create_vertex_array()?;
            let buffers = [gl.create_buffer()?, gl.create_buffer()?];
            let echo = Self { vao, buffers, corners, triangles, frames: 0 };
            echo.send(gl);
            Ok(echo)
        }
    }

    unsafe fn send(&self, gl: &glow::Context) {
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.buffers[1]));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &self.triangles, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffers[0]));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &self.corners, glow::STATIC_DRAW);
        }
    }

    /// Called after each frame. Forgets the mesh once it went out often enough, and returns whether
    /// there is still something to do.
    ///
    /// # Safety
    /// The context must be current.
    pub unsafe fn again(echo: &mut Option<Self>, gl: &glow::Context) -> bool {
        let Some(own) = echo else { return false };
        own.frames += 1;
        if AGAIN.contains(&own.frames) {
            unsafe {
                own.send(gl);
                gl.bind_vertex_array(None);
            }
        }
        if own.frames >= AGAIN[1] {
            *echo = None;
        }
        true
    }
}

#[derive(Default)]
pub(super) struct Pending {
    sent: Vec<Sent>,
    skins: Vec<(usize, u32)>,
}

impl Pending {
    pub(super) fn is_empty(&self) -> bool {
        self.sent.is_empty() && self.skins.is_empty()
    }

    /// The last write wins even when the painter reuses a slot twice in the same draw.
    /// Nothing samples the texture between these writes.
    fn keep_latest(uploads: &mut Vec<Upload>) {
        let mut last = [None; PICTURES];
        let mut reused = false;
        for (i, item) in uploads.iter().enumerate() {
            if let Upload::Picture { slot, .. } = item {
                reused |= last[*slot].replace(i).is_some();
            }
        }
        if reused {
            let mut index = 0;
            uploads.retain(|item| {
                let stale =
                    matches!(item, Upload::Picture { slot, .. } if last[*slot] != Some(index));
                index += 1;
                !stale
            });
        }
    }

    /// A new picture always goes out now. Of its repeats only one per frame goes out, oldest
    /// deadline first, and none beside a new picture unless it waited for long. A slot that changes
    /// again cancels even an overdue repeat.
    pub(super) fn send(
        &mut self,
        uploads: &mut Vec<Upload>,
        mut submit: impl FnMut(&Upload),
    ) -> bool {
        Self::keep_latest(uploads);
        self.sent.retain(|old| !uploads.iter().any(|new| over(&old.upload, new)));
        let mut any = !uploads.is_empty();
        let busy = uploads.iter().any(is_heavy);
        let mut picture = None;
        for (index, sent) in self.sent.iter_mut().enumerate() {
            sent.frames += 1;
            let Some(late) = sent.frames.checked_sub(AGAIN[sent.next]) else { continue };
            if is_heavy(&sent.upload) {
                if (!busy || late > PATIENCE) && picture.is_none_or(|(_, longest)| late > longest) {
                    picture = Some((index, late));
                }
            } else {
                submit(&sent.upload);
                sent.next += 1;
                any = true;
            }
        }
        if let Some((index, _)) = picture {
            let sent = &mut self.sent[index];
            submit(&sent.upload);
            sent.next += 1;
            any = true;
        }
        self.sent.retain(|sent| sent.next < AGAIN.len());
        for item in uploads.drain(..) {
            submit(&item);
            match item {
                Upload::Skin(page) => {
                    // Keep the Thor driver workaround on native displays. WebGL rebuilds the
                    // painter's textures on context loss, so a timed second decode would stall an
                    // otherwise healthy display.
                    if !cfg!(target_arch = "wasm32") {
                        self.skins.push((page, 0));
                    }
                }
                upload => self.sent.push(Sent { upload, frames: 0, next: 0 }),
            }
        }
        // Unpacking a skin page takes a while. Only one comes back on a frame.
        self.skins.iter_mut().for_each(|(_, frames)| *frames += 1);
        if self.skins.first().is_some_and(|(_, frames)| *frames > SKIN_AGAIN) {
            let (page, _) = self.skins.remove(0);
            submit(&Upload::Skin(page));
            any = true;
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use cartigan_ui::art::Image;

    use super::*;

    fn picture(slot: usize, value: u8) -> Upload {
        let width = if value == 0 { 1 } else { 2 };
        let image = Image::new(width, 1, vec![value; width as usize * 4]).unwrap();
        Upload::Picture { slot, image: Arc::new(image) }
    }

    fn frame(queue: &mut Pending, mut uploads: Vec<Upload>) -> Vec<(usize, u8)> {
        let mut writes = Vec::new();
        let sent = queue.send(&mut uploads, |item| {
            let Upload::Picture { slot, image } = item else { panic!("expected a picture") };
            writes.push((*slot, image.pixels[0]));
        });
        assert!(uploads.is_empty());
        assert_eq!(sent, !writes.is_empty());
        writes
    }

    #[test]
    fn every_slot_is_immediate_then_only_one_picture_repeats_at_a_time() {
        let mut queue = Pending::default();
        let all = (0..PICTURES).map(|slot| picture(slot, 1)).collect();
        assert_eq!(frame(&mut queue, all), (0..PICTURES).map(|slot| (slot, 1)).collect::<Vec<_>>());
        for age in 1..=9 + PICTURES {
            let writes = frame(&mut queue, vec![]);
            let due = (1..1 + PICTURES).chain(9..9 + PICTURES).position(|f| f == age);
            assert_eq!(writes, due.map(|i| (i % PICTURES, 1)).into_iter().collect::<Vec<_>>());
        }
        assert!(queue.is_empty());
    }

    #[test]
    fn a_slot_never_resurrects_a_replaced_or_cleared_picture() {
        let mut queue = Pending::default();
        assert_eq!(
            frame(&mut queue, vec![picture(0, 1), picture(1, 2), picture(0, 3)]),
            [(1, 2), (0, 3)]
        );
        assert_eq!(frame(&mut queue, vec![]), [(1, 2)]);
        // Slot 0 is overdue, slot 1 still has a second repeat to come.
        assert_eq!(frame(&mut queue, vec![picture(0, 4), picture(1, 0)]), [(0, 4), (1, 0)]);
        for age in 1..=9 {
            let mut writes = frame(&mut queue, vec![]);
            writes.sort_unstable();
            if age == 1 || age == 9 {
                assert_eq!(writes, [(0, 4), (1, 0)]);
            } else {
                assert!(writes.is_empty());
            }
        }
        assert!(queue.is_empty());
    }

    #[test]
    fn scrolling_does_not_starve_a_stable_cover() {
        let mut queue = Pending::default();
        frame(&mut queue, vec![picture(0, 1), picture(1, 2)]);
        let mut seen = vec![];
        for age in 1..=24 {
            let other = (2..PICTURES).map(|slot| picture(slot, age)).collect();
            let writes = frame(&mut queue, other);
            if writes.contains(&(1, 2)) {
                seen.push(age);
            }
        }
        assert_eq!(seen, [15, 23]);
        for _ in 0..9 + PICTURES {
            frame(&mut queue, vec![]);
        }
        assert!(queue.is_empty());
    }

    #[test]
    fn small_pictures_come_again_one_by_one_and_not_beside_new_ones() {
        let mut queue = Pending::default();
        let image = Arc::new(Image::new(2, 1, vec![9; 8]).unwrap());
        let mut items: Vec<_> =
            (0..3).map(|x| Upload::Art { x: 2 * x, y: 0, image: image.clone() }).collect();
        let mut counts = vec![];
        for age in 0..=14 {
            if age == 2 {
                items.push(picture(0, 1));
            }
            let mut count = 0;
            queue.send(&mut items, |_| count += 1);
            counts.push(count);
        }
        // Three at once, then one in each frame, but for the one with something new.
        assert_eq!(counts[..5], [3, 1, 1, 1, 1]);
        assert!(counts[1..].iter().all(|count| *count <= 1));
    }

    #[test]
    fn glyphs_and_skin_pages_keep_their_own_schedule() {
        let mut queue = Pending::default();
        let glyph = Upload::Glyph { x: 0, y: 0, w: 1, h: 1, pixels: vec![255] };
        let mut items = vec![picture(0, 1), picture(1, 2), glyph, Upload::Skin(2), Upload::Skin(3)];
        let mut letters = vec![];
        let mut skins = vec![];
        for age in 0..=26 {
            queue.send(&mut items, |item| match item {
                Upload::Glyph { .. } => letters.push(age),
                Upload::Skin(page) => skins.push((age, *page)),
                _ => {}
            });
        }
        assert_eq!(letters, [0, 1, 9]);
        assert_eq!(skins, [(0, 2), (0, 3), (24, 2), (25, 3)]);
        assert!(queue.is_empty());
    }
}
