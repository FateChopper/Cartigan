//! The 3D scenes on the upper screen: the case, what is in it, and the console it goes into.

use std::sync::Arc;

use crate::app::{App, EJECT, RITUAL_FULL, View};
use crate::art::Image;
use crate::geometry::Mat4;
use crate::media::{Form, Media, finish, media};
use crate::mesh::{Mesh, disc, slab};
use crate::paint::{Model, Painter};
use crate::theme::Color;
use crate::tween::{mix, phase};

const CASE: (f32, f32) = (1.42, 1.9);
/// How far the front cover swings open, in radians.
const OPEN: f32 = 2.2;

struct Look {
    media: Media,
    shell: Color,
    case: Color,
    front: Option<usize>,
    back: Option<usize>,
    /// What is printed on the cartridge or disc, and its width to height.
    label: Option<usize>,
    label_aspect: f32,
}

impl Look {
    fn print(&self, painter: &mut Painter, model: usize, aspect: f32) {
        painter.models[model].front = self.label;
        if self.label.is_none() {
            // Blank paper until the label is ready, without a flash of white.
            painter.models[model].color = self.shell.mix(Color::BLACK, 0.45);
        }
        painter.models[model].crop =
            ((aspect / self.label_aspect).min(1.0), (self.label_aspect / aspect).min(1.0));
    }
}

fn part(painter: &mut Painter, mesh: Mesh, transform: Mat4, color: Color, gloss: f32) -> usize {
    painter.models.push(Model {
        mesh,
        transform,
        color,
        front: None,
        back: None,
        crop: (1.0, 1.0),
        gloss,
        glow: 0.0,
    });
    painter.models.len() - 1
}

/// The cartridge, card or disc itself, about 1.2 units wide and centered on its origin.
fn game_piece(painter: &mut Painter, at: Mat4, look: &Look) {
    let (w, h) = look.media.size;
    let shade = |by: f32| look.shell.mix(Color::BLACK, by);
    let gold = Color::hex(0xd0a449);
    match look.media.form {
        Form::Disc => {
            let index = part(painter, disc(w), at, look.shell, 1.0);
            look.print(painter, index, 1.0);
        }
        Form::Cartridge => {
            part(painter, slab(w, h, 0.17, 0.06), at, look.shell, 0.35);
            // The label sits below the grip ridges.
            let label = at * Mat4::translate(0.0, -h * 0.09, 0.086);
            part(painter, slab(w * 0.87, h * 0.7, 0.006, 0.04), label, shade(0.35), 0.1);
            let index = part(
                painter,
                slab(w * 0.83, h * 0.66, 0.008, 0.03),
                label * Mat4::translate(0.0, 0.0, 0.003),
                Color::WHITE,
                0.5,
            );
            look.print(painter, index, w * 0.83 / (h * 0.66));
            for ridge in 0..3 {
                let y = h * (0.43 - ridge as f32 * 0.055);
                part(
                    painter,
                    slab(w * 0.56, 0.022, 0.02, 0.01),
                    at * Mat4::translate(0.0, y, 0.086),
                    shade(0.25),
                    0.2,
                );
            }
            part(
                painter,
                slab(w * 0.7, 0.07, 0.07, 0.01),
                at * Mat4::translate(0.0, -h / 2.0 - 0.02, 0.0),
                gold,
                1.0,
            );
        }
        Form::Card => {
            part(painter, slab(w, h, 0.075, 0.07), at, look.shell, 0.4);
            let label = at * Mat4::translate(0.0, h * 0.05, 0.038);
            let index =
                part(painter, slab(w * 0.86, h * 0.76, 0.006, 0.04), label, Color::WHITE, 0.5);
            look.print(painter, index, w * 0.86 / (h * 0.76));
            for pin in 0..6 {
                let x = (pin as f32 - 2.5) * w * 0.13;
                part(
                    painter,
                    slab(w * 0.08, h * 0.16, 0.008, 0.01),
                    at * Mat4::translate(x, -h * 0.36, -0.038),
                    gold,
                    1.0,
                );
            }
        }
    }
}

/// The box. `open` runs from 0 to 1. The game shows inside once the cover starts to move.
fn case(painter: &mut Painter, at: Mat4, look: &Look, open: f32, holds_game: bool) {
    let (w, h) = CASE;
    let back =
        part(painter, slab(w, h, 0.1, 0.05), at * Mat4::translate(0.0, 0.0, -0.05), look.case, 0.6);
    painter.models[back].back = look.back;
    if open > 0.01 {
        let well = at * Mat4::translate(0.0, 0.0, 0.002);
        part(
            painter,
            slab(w * 0.92, h * 0.94, 0.01, 0.04),
            well,
            look.case.mix(Color::BLACK, 0.45),
            0.1,
        );
        if holds_game {
            game_piece(painter, at * Mat4::translate(0.03, 0.0, 0.06) * Mat4::scale(0.92), look);
        }
    }
    let hinge = Mat4::translate(-w / 2.0, 0.0, 0.0)
        * Mat4::rotate_y(-OPEN * open)
        * Mat4::translate(w / 2.0, 0.0, 0.035);
    let front = part(painter, slab(w, h, 0.07, 0.05), at * hinge, look.case, 0.8);
    painter.models[front].front = look.front;
}

fn console(painter: &mut Painter, at: Mat4, look: &Look, lid: f32, power: f32) {
    let body = Color::hex(0x3a3d47);
    let dark = Color::hex(0x0c0d11);
    let trim = Color::hex(0xc9a04a);
    part(painter, slab(2.9, 0.62, 1.7, 0.1), at, body, 0.5);
    part(painter, slab(2.92, 0.035, 1.72, 0.015), at * Mat4::translate(0.0, -0.1, 0.0), trim, 1.0);
    if look.media.form == Form::Disc {
        let flat = Mat4::rotate_x(-std::f32::consts::FRAC_PI_2);
        part(
            painter,
            slab(1.42, 1.42, 0.02, 0.7),
            at * Mat4::translate(0.0, 0.312, 0.0) * flat,
            dark,
            0.2,
        );
        let hinge = Mat4::translate(0.0, 0.33, -0.76)
            * Mat4::rotate_x(-1.25 * lid)
            * Mat4::translate(0.0, 0.03, 0.76);
        part(
            painter,
            slab(1.6, 1.52, 0.05, 0.2),
            at * hinge * flat,
            body.mix(Color::WHITE, 0.08),
            0.9,
        );
    } else {
        let w = look.media.size.0;
        part(
            painter,
            slab(w + 0.3, 0.05, 0.55, 0.02),
            at * Mat4::translate(0.0, 0.31, 0.0),
            body.mix(Color::WHITE, 0.08),
            0.5,
        );
        part(
            painter,
            slab(w + 0.1, 0.02, 0.27, 0.008),
            at * Mat4::translate(0.0, 0.33, 0.0),
            dark,
            0.0,
        );
    }
    let led = part(
        painter,
        slab(0.16, 0.05, 0.03, 0.02),
        at * Mat4::translate(1.05, 0.08, 0.85),
        Color::hex(0x5a1f1f).mix(Color::hex(0xff5a3c), power),
        0.2,
    );
    painter.models[led].glow = power;
}

fn ritual(painter: &mut Painter, t: f32, look: &Look) {
    let lift = phase(t, 0.9, 1.4);
    // The case turns to the player, opens, hands over the game and drops out of view.
    if t < 1.75 {
        let settle = phase(t, 0.0, 0.45);
        let leave = phase(t, 1.2, 1.7);
        let at =
            Mat4::translate(mix(1.25, 0.35, settle), mix(0.0, -3.6, leave), mix(0.0, 1.0, settle))
                * Mat4::rotate_y(mix(-0.42, 0.0, settle));
        case(painter, at, look, phase(t, 0.35, 0.95), lift <= 0.0);
    }
    let rise = phase(t, 1.35, 1.9);
    let is_disc = look.media.form == Form::Disc;
    let lid = phase(t, 1.5, 1.85) * (1.0 - phase(t, 2.3, 2.5));
    let tilt = Mat4::rotate_x(0.42);
    let base = Mat4::translate(0.0, mix(-3.6, -1.05, rise), 0.0) * tilt;
    if rise > 0.0 {
        console(painter, base, look, lid, phase(t, 2.5, 2.62));
    }
    if lift > 0.0 {
        // Out of the case, up, then down into the console.
        let over = phase(t, 1.4, 1.9);
        let down = phase(t, 1.95, 2.28);
        let (_, h) = look.media.size;
        let held = Mat4::translate(
            mix(0.38, 0.0, over),
            mix(0.0, 0.75, lift),
            mix(1.05, 1.6, lift) * (1.0 - over),
        );
        let at = if is_disc {
            let height = mix(1.75, 0.335, down);
            let flat = Mat4::rotate_x(-std::f32::consts::FRAC_PI_2 * over);
            if over > 0.0 {
                let to = Mat4::translate(0.0, mix(-1.05, -1.05, over), 0.0)
                    * tilt
                    * Mat4::translate(0.0, height, 0.0)
                    * flat;
                blend(held, to, over)
            } else {
                held
            }
        } else {
            // Goes in far enough that the label's top still shows.
            let height = mix(1.75, 0.33 + h * 0.12, down);
            blend(held, base * Mat4::translate(0.0, height, 0.0), over)
        };
        game_piece(painter, at, look);
    }
}

/// Moves between two poses. Good enough for the small rotations here.
fn blend(from: Mat4, to: Mat4, t: f32) -> Mat4 {
    if t >= 1.0 {
        return to;
    }
    let mut m = Mat4(std::array::from_fn(|i| mix(from.0[i], to.0[i], t)));
    // Restore the length of each axis, which a straight mix shortens.
    for axis in 0..3 {
        let part = &mut m.0[axis * 4..axis * 4 + 3];
        let length = part.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.001);
        part.iter_mut().for_each(|v| *v /= length);
    }
    m
}

/// Adds the scene for the current view. Returns the cover's color for the room light.
pub fn build(app: &mut App, painter: &mut Painter, now: f64) -> Option<Color> {
    let index = if app.view == View::Paused {
        app.session_game()?
    } else {
        *app.shown.get(app.selected)?
    };
    let front: Option<Arc<Image>> = app.cover(index, true);
    let back = app.back_cover(index);
    let label = app.label_art(index, true);
    let system = media(&app.games[index].system);
    let color = finish(app.finish_of(index));
    let tint = front.as_ref().map(|image| image.tint);
    let look = Look {
        media: system,
        shell: color.unwrap_or(system.shell),
        case: color.unwrap_or(Color::hex(0x2a2d36)),
        front: painter.model_art(0, front.as_ref()),
        back: painter.model_art(1, back.as_ref()),
        label: painter.model_art(2, label.as_ref()),
        label_aspect: label.map_or(1.0, |image| image.width as f32 / image.height as f32),
    };
    let arrive = app.arrive.at(now);
    // The sway fades out instead of stopping.
    let left = ((app.sway_until - now) as f32).clamp(0.0, 1.5) / 1.5;
    let sway = (now * 1.4).sin() as f32 * 0.09 * left;
    match app.view {
        View::Ritual { start } => ritual(painter, ((now - start) as f32).min(RITUAL_FULL), &look),
        View::Inspect => {
            let zoom = mix(0.9, 1.22, arrive);
            let open = app.open.at(now);
            let at = Mat4::translate(mix(1.3, 1.45 + 0.35 * open, arrive), 0.0, 0.0)
                * Mat4::rotate_x(app.pitch.at(now))
                * Mat4::rotate_y(app.yaw.at(now) + mix(-0.42, -0.2 * (1.0 - open), arrive))
                * Mat4::scale(zoom);
            case(painter, at, &look, open, true);
        }
        View::Tab(_) => {
            let rise = (1.0 - arrive) * -0.5;
            let turn = (1.0 - arrive) * 0.9;
            let at =
                Mat4::translate(1.05, 0.12 + rise, -0.35) * Mat4::rotate_y(-0.42 - turn + sway);
            case(painter, at, &look, 0.0, true);
            let at = Mat4::translate(2.05, -0.52 + rise * 1.6, 0.75)
                * Mat4::rotate_y(0.28 + turn + sway * 1.5)
                * Mat4::rotate_z(-0.05)
                * Mat4::scale(0.86);
            game_piece(painter, at, &look);
        }
        View::Paused => {
            // Still in the console, with the light on, until it is taken out.
            let base = Mat4::translate(1.35, -0.75, 0.2)
                * Mat4::rotate_x(0.42)
                * Mat4::rotate_y(-0.38 - 0.5 * (1.0 - arrive) + sway * 0.5);
            let out =
                app.eject.map_or(0.0, |since| phase((now - since) as f32, 0.05, EJECT as f32));
            let pressed = app.hold.map_or(0.0, |since| phase((now - since) as f32, 0.15, 0.65));
            let disc = look.media.form == Form::Disc;
            console(painter, base, &look, phase(out, 0.0, 0.6), 1.0 - out);
            if disc {
                if out > 0.0 {
                    let at = Mat4::translate(0.0, 0.335 + 1.5 * phase(out, 0.4, 1.0), 0.0);
                    game_piece(
                        painter,
                        base * at * Mat4::rotate_x(-std::f32::consts::FRAC_PI_2),
                        &look,
                    );
                }
            } else {
                let height = 0.33 + look.media.size.1 * (0.12 + 0.05 * pressed) + 1.1 * out;
                game_piece(painter, base * Mat4::translate(0.0, height, 0.0), &look);
            }
        }
        View::Playing | View::Manual { .. } => {}
    }
    tint
}
