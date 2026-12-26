//! Pictures of the old and the new page, for the passage from one to the other.

use cartigan_ui::passage::{Passage, Pose};
use cartigan_ui::theme::Color;
use glow::HasContext;

pub const VERTEX: &str = r"#version 300 es
precision highp float;
uniform vec4 u_old;
uniform vec4 u_new;
out vec2 v_old;
out vec2 v_new;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_old = (corner - 0.5 - u_old.yz) / u_old.x + 0.5;
    v_new = (corner - 0.5 - u_new.yz) / u_new.x + 0.5;
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";

pub const FRAGMENT: &str = r"#version 300 es
precision highp float;
in vec2 v_old;
in vec2 v_new;
uniform vec4 u_old;
uniform vec4 u_new;
uniform vec4 u_rect;   // middle and half size of the sheet, in pixels from the top left
uniform vec4 u_sheet;  // corner radius, shadow, 1 + weight (below 0 the old page is on top), unit
uniform vec4 u_tint;
uniform vec4 u_dim;
uniform vec2 u_corner; // where this part of the screen begins, in pixels from the lower left
uniform vec4 u_view;   // size in pixels, and the heights of the bands
uniform sampler2D u_from;
uniform sampler2D u_to;
out vec4 color;
vec4 look(sampler2D page, vec2 at, float weight) {
    vec2 edge = step(vec2(0.0), at) * step(at, vec2(1.0));
    return texture(page, at) * (edge.x * edge.y * weight);
}
vec4 over(vec4 top, vec4 below) { return top + below * (1.0 - top.a); }
void main() {
    vec2 here = gl_FragCoord.xy - u_corner, at = vec2(here.x, u_view.y - here.y);
    if (at.y < u_view.z || at.y > u_view.y - u_view.w) {
        color = texture(u_to, here / u_view.xy);
        return;
    }
    vec4 a = look(u_from, v_old, u_old.w), b = look(u_to, v_new, u_new.w);
    if (u_sheet.w == 0.0) {
        // Added up, so what both pages have in common stays as it is.
        color = a + b;
        return;
    }
    vec4 top = u_sheet.z > 0.0 ? b : a, below = u_sheet.z > 0.0 ? a : b;
    vec2 far = abs(at - u_rect.xy) - u_rect.zw + u_sheet.x;
    float away = length(max(far, 0.0)) + min(max(far.x, far.y), 0.0) - u_sheet.x;
    // The shadow falls a little downward.
    vec2 low = abs(at - u_rect.xy - vec2(0.0, 5.0 * u_sheet.w)) - u_rect.zw + u_sheet.x;
    float fall = length(max(low, 0.0)) + min(max(low.x, low.y), 0.0) - u_sheet.x;
    float shade = 0.34 * u_sheet.y * exp(-max(fall, 0.0) / (11.0 * u_sheet.w));
    below = over(u_dim, below);
    below = over(vec4(0.03, 0.08, 0.16, 1.0) * shade, below);
    color = mix(below, over(top, u_tint), clamp(0.5 - away, 0.0, 1.0) * (abs(u_sheet.z) - 1.0));
}";

/// Where pages are drawn before they go on the screen.
pub struct Pages {
    pub size: (i32, i32),
    /// Many samples per pixel, for smooth edges of what is in 3D.
    pub canvas: glow::Framebuffer,
    buffers: [glow::Renderbuffer; 2],
    pictures: [glow::Framebuffer; 2],
    pub textures: [glow::Texture; 2],
}

impl Pages {
    /// # Safety
    /// The context must be current on this thread.
    pub unsafe fn new(gl: &glow::Context, size: (i32, i32)) -> Result<Self, String> {
        let (w, h) = size;
        // On a 4K screen edges are fine without, and the memory is better kept.
        let samples = if w * h > 3_000_000 { 0 } else { 4 };
        unsafe {
            let canvas = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(canvas));
            let buffers = [gl.create_renderbuffer()?, gl.create_renderbuffer()?];
            for (buffer, format, place) in [
                (buffers[0], glow::RGBA8, glow::COLOR_ATTACHMENT0),
                (buffers[1], glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT),
            ] {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(buffer));
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, samples, format, w, h);
                gl.framebuffer_renderbuffer(
                    glow::FRAMEBUFFER,
                    place,
                    glow::RENDERBUFFER,
                    Some(buffer),
                );
            }
            let whole = |gl: &glow::Context| {
                gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE
            };
            let mut complete = whole(gl);
            let textures = [gl.create_texture()?, gl.create_texture()?];
            let pictures = [gl.create_framebuffer()?, gl.create_framebuffer()?];
            for (texture, picture) in textures.into_iter().zip(pictures) {
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(texture));
                gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGBA8, w, h);
                for (name, value) in [
                    (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, name, value as i32);
                }
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(picture));
                gl.framebuffer_texture_2d(
                    glow::FRAMEBUFFER,
                    glow::COLOR_ATTACHMENT0,
                    glow::TEXTURE_2D,
                    Some(texture),
                    0,
                );
                complete &= whole(gl);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            let pages = Self { size, canvas, buffers, pictures, textures };
            if complete {
                Ok(pages)
            } else {
                pages.delete(gl);
                Err("no room for a passage".into())
            }
        }
    }

    /// Turns what is on the canvas into picture 0, the old page, or 1, the new one.
    ///
    /// # Safety
    /// The context must be current on this thread.
    pub unsafe fn keep(&self, gl: &glow::Context, picture: usize) {
        let (w, h) = self.size;
        unsafe {
            gl.disable(glow::SCISSOR_TEST);
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self.canvas));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(self.pictures[picture]));
            gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
            gl.invalidate_framebuffer(
                glow::READ_FRAMEBUFFER,
                &[glow::COLOR_ATTACHMENT0, glow::DEPTH_ATTACHMENT],
            );
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        }
    }

    /// Lets the two pictures trade places.
    pub fn turn(&mut self) {
        self.pictures.swap(0, 1);
        self.textures.swap(0, 1);
    }

    /// # Safety
    /// The context must be current on this thread.
    pub unsafe fn delete(&self, gl: &glow::Context) {
        unsafe {
            for frame in [self.canvas, self.pictures[0], self.pictures[1]] {
                gl.delete_framebuffer(frame);
            }
            for buffer in self.buffers {
                gl.delete_renderbuffer(buffer);
            }
            for texture in self.textures {
                gl.delete_texture(texture);
            }
        }
    }
}

/// Scale, shift and weight as the shader wants them. Down is down for a page and up for OpenGL.
fn numbers(pose: Pose) -> [f32; 4] {
    [pose.scale, pose.shift[0], -pose.shift[1], pose.weight]
}

/// Every number that the shader needs, by the names in [`NAMES`]. `size` is the screen in pixels
/// and `y` its lower edge.
pub fn values(passage: &Passage, size: (f32, f32)) -> [[f32; 4]; 7] {
    let clear = |color: Color| {
        let [r, g, b, a] = color.0;
        [r * a, g * a, b * a, a]
    };
    let [top, low] = passage.hold;
    let view = [size.0, size.1, top, low];
    let (old, new) = (numbers(passage.old), numbers(passage.new));
    let Some(sheet) = passage.sheet else {
        return [old, new, [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], view];
    };
    let (x, y) = sheet.rect.center();
    let rect = [x, y, sheet.rect.w / 2.0, sheet.rect.h / 2.0];
    let unit = size.1 / 364.0;
    let side = if sheet.rising { 1.0 } else { -1.0 };
    let shape = [sheet.round, sheet.shadow * sheet.weight, side * (1.0 + sheet.weight), unit];
    [old, new, rect, shape, clear(sheet.tint), clear(sheet.dim), view]
}

pub const NAMES: [&str; 7] = ["u_old", "u_new", "u_rect", "u_sheet", "u_tint", "u_dim", "u_view"];
