//! Pictures of the old and the new page, for the passage from one to the other.

use cartigan_ui::passage::{Passage, Pose};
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
uniform sampler2D u_from;
uniform sampler2D u_to;
out vec4 color;
vec4 look(sampler2D page, vec2 at, float weight) {
    vec2 edge = step(vec2(0.0), at) * step(at, vec2(1.0));
    return texture(page, at) * (edge.x * edge.y * weight);
}
void main() {
    // Added up, so what both pages have in common stays as it is.
    color = look(u_from, v_old, u_old.w) + look(u_to, v_new, u_new.w);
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

pub fn poses(passage: &Passage) -> [[f32; 4]; 2] {
    [numbers(passage.old), numbers(passage.new)]
}
