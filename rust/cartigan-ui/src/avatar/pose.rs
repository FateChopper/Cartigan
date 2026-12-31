//! Split from `avatar.rs` so this part can be read on its own.

use super::*;
use crate::geometry::{Mat4, Rect};
use crate::tween::mix;
use std::sync::Arc;

/// How the character holds itself. Angles are in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stance {
    /// Each arm away from the body, and to the front.
    pub arms: [[f32; 2]; 2],
    /// Each elbow, up along the side and to the front.
    pub elbows: [[f32; 2]; 2],
    /// Each leg away from the other, and to the front.
    pub legs: [[f32; 2]; 2],
    /// Each knee, bent to the back.
    pub knees: [f32; 2],
    /// How far both legs turn outward at the hips.
    pub open: f32,
    /// The whole character around its hips: to the front, and to its side.
    pub tilt: [f32; 2],
    /// How much it rests on whatever of it is lowest, at 1, and not on its feet.
    pub rest: f32,
    /// Off the ground.
    pub lift: f32,
    /// The head to its side, down, and around.
    pub head: [f32; 3],
    pub yaw: f32,
    /// How far the eyes are closed.
    pub lids: f32,
    /// Moves of a hand, the head and the whole character while it holds the pose.
    pub lively: [f32; 3],
    pub face: Mien,
}

/// What a face shows. Everything is 0 on a calm one.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mien {
    /// Where the eyes look, from -1 to 1 to its left and up.
    pub gaze: [f32; 2],
    /// From -1 for a frown to 1 for surprise.
    pub brows: f32,
    /// An open smile takes the place of the mouth at 1.
    pub smile: f32,
    /// Eyes that laugh take the place of the eyes at 1.
    pub glad: f32,
}

impl Mien {
    const CALM: Self = Self { gaze: [0.0; 2], brows: 0.0, smile: 0.0, glad: 0.0 };

    pub fn toward(&self, to: &Self, t: f32) -> Self {
        Self {
            gaze: std::array::from_fn(|i| mix(self.gaze[i], to.gaze[i], t)),
            brows: mix(self.brows, to.brows, t),
            smile: mix(self.smile, to.smile, t),
            glad: mix(self.glad, to.glad, t),
        }
    }
}

pub(super) const LAX: [f32; 2] = [0.26, 0.02];
pub(super) const BENT: [f32; 2] = [0.0, 0.22];

pub(super) const RELAXED: Stance = Stance {
    arms: [LAX, LAX],
    elbows: [BENT, BENT],
    legs: [[0.0; 2]; 2],
    knees: [0.0; 2],
    open: 0.0,
    tilt: [0.0; 2],
    rest: 0.0,
    lift: 0.0,
    head: [0.0; 3],
    yaw: 0.0,
    lids: 0.0,
    lively: [0.0, 0.02, 0.0],
    face: Mien::CALM,
};

impl Default for Stance {
    fn default() -> Self {
        RELAXED
    }
}

/// The places of some poses in [`STANCES`].
pub const HELLO: usize = 1;
pub const HOORAY: usize = 2;
pub const TADA: usize = 6;
pub const HERO: usize = 7;
pub const ASLEEP: usize = 8;
pub const LAUGHING: usize = 10;
pub const SURPRISED: usize = 11;
pub const DANCING: usize = 20;
pub const JUMPING: usize = 19;
pub const PEACE: usize = 22;
pub const STRONG: usize = 26;

pub const STANCES: [(&str, Stance); 32] = [
    ("Relaxed", RELAXED),
    (
        "Hello",
        Stance {
            arms: [LAX, [1.85, 0.5]],
            elbows: [BENT, [0.75, 0.0]],
            head: [0.12, 0.0, 0.0],
            yaw: 0.1,
            lively: [0.42, 0.03, 0.0],
            face: Mien { brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Hooray",
        Stance {
            arms: [[2.2, 0.1], [2.2, 0.1]],
            elbows: [[0.42, 0.0], [0.42, 0.0]],
            head: [0.0, -0.16, 0.0],
            lively: [0.16, 0.02, 0.12],
            face: Mien { brows: 0.6, smile: 1.0, glad: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Cool",
        Stance {
            arms: [[0.75, -0.15], [0.75, -0.15]],
            elbows: [[-1.45, 0.25], [-1.45, 0.25]],
            head: [-0.14, 0.05, -0.35],
            yaw: 0.62,
            lids: 0.42,
            ..RELAXED
        },
    ),
    (
        "Thinking",
        Stance {
            arms: [[0.12, 0.45], [0.0, 1.0]],
            elbows: [[-1.1, 0.5], [-0.42, 1.2]],
            head: [-0.18, -0.08, 0.3],
            yaw: -0.24,
            lively: [0.03, 0.05, 0.0],
            face: Mien { gaze: [0.8, 0.9], brows: 0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Shy",
        Stance {
            arms: [[0.1, 0.55], [0.1, 0.55]],
            elbows: [[-0.75, 0.75], [-0.75, 0.75]],
            head: [0.2, 0.2, -0.25],
            yaw: 0.3,
            lids: 0.1,
            lively: [0.02, 0.05, 0.0],
            face: Mien { gaze: [-0.9, -0.7], brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Ta-da",
        Stance {
            arms: [[1.3, 0.25], [1.3, 0.25]],
            elbows: [[0.5, 0.2], [0.5, 0.2]],
            head: [0.1, -0.08, 0.0],
            lively: [0.05, 0.03, 0.03],
            face: Mien { smile: 1.0, brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Hero",
        Stance {
            arms: [[0.75, -0.15], [2.2, 0.35]],
            elbows: [[-1.45, 0.25], [0.45, 0.0]],
            head: [0.0, -0.22, 0.15],
            yaw: -0.4,
            lively: [0.0, 0.01, 0.0],
            face: Mien { gaze: [0.3, 0.8], brows: -0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Asleep",
        Stance {
            arms: [[0.2, 0.0], [0.2, 0.0]],
            head: [0.3, 0.2, 0.0],
            yaw: 0.12,
            lids: 1.0,
            lively: [0.0, 0.05, 0.0],
            ..RELAXED
        },
    ),
    (
        "Playing",
        Stance {
            arms: [[0.22, 0.62], [0.22, 0.62]],
            elbows: [[-0.5, 1.05], [-0.5, 1.05]],
            head: [-0.06, 0.16, 0.12],
            yaw: 0.2,
            lively: [0.0, 0.03, 0.02],
            face: Mien { gaze: [0.0, -0.8], brows: -0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Laughing",
        Stance {
            arms: [[0.3, 0.5], [0.3, 0.5]],
            elbows: [[-1.0, 0.8], [-1.0, 0.8]],
            head: [0.14, -0.14, 0.0],
            yaw: -0.12,
            lively: [0.0, 0.06, 0.05],
            face: Mien { smile: 1.0, glad: 1.0, brows: 0.3, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Surprised",
        Stance {
            arms: [[0.95, 0.5], [0.95, 0.5]],
            elbows: [[1.6, 0.4], [1.6, 0.4]],
            head: [0.0, -0.08, 0.1],
            lively: [0.03, 0.02, 0.0],
            face: Mien { smile: 0.85, brows: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Sitting",
        Stance {
            arms: [[0.42, -0.62], [0.42, -0.62]],
            elbows: [[0.0, 0.05], [0.0, 0.05]],
            legs: [[0.0, 1.42], [0.0, 1.32]],
            knees: [0.16, 0.42],
            open: 0.2,
            tilt: [-0.12, 0.0],
            rest: 1.0,
            head: [0.08, 0.02, 0.1],
            yaw: 0.42,
            lively: [0.0, 0.04, 0.0],
            ..RELAXED
        },
    ),
    (
        "Cozy",
        Stance {
            arms: [[0.32, 0.52], [0.32, 0.52]],
            elbows: [[-0.1, 0.42], [-0.1, 0.42]],
            legs: [[1.15, 1.42], [1.15, 1.42]],
            knees: [2.05, 2.05],
            open: 0.95,
            rest: 1.0,
            yaw: 0.12,
            lively: [0.0, 0.03, 0.0],
            face: Mien { glad: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "One knee",
        Stance {
            arms: [[0.3, 1.12], [0.3, 0.05]],
            elbows: [[-0.3, 0.55], [-0.2, 0.25]],
            legs: [[0.05, 1.5], [0.05, 0.0]],
            knees: [1.5, 1.62],
            open: 0.12,
            rest: 1.0,
            head: [0.08, -0.12, 0.0],
            yaw: -0.52,
            lively: [0.0, 0.03, 0.0],
            face: Mien { smile: 1.0, brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Lounging",
        Stance {
            arms: [[1.2, 0.5], [0.28, 0.18]],
            elbows: [[1.1, 0.9], [-0.35, 0.35]],
            legs: [[0.0, 0.12], [0.0, 0.42]],
            knees: [0.2, 0.75],
            tilt: [0.0, 1.32],
            rest: 1.0,
            head: [-0.62, 0.0, 0.0],
            lively: [0.0, 0.04, 0.0],
            face: Mien { brows: 0.3, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Daydream",
        Stance {
            arms: [[0.25, 2.25], [0.25, 2.25]],
            elbows: [[-0.35, 1.5], [-0.35, 1.5]],
            legs: [[0.08, 0.0], [0.08, 0.0]],
            knees: [1.5, 1.05],
            tilt: [1.36, 0.0],
            rest: 1.0,
            head: [0.12, -1.3, 0.0],
            yaw: 0.62,
            lively: [0.0, 0.06, 0.0],
            face: Mien { gaze: [0.6, 0.7], brows: 0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Stargazing",
        Stance {
            arms: [[2.25, -0.1], [2.25, -0.1]],
            elbows: [[1.75, 0.2], [1.75, 0.2]],
            legs: [[0.02, 0.62], [0.02, 0.12]],
            knees: [1.25, 0.1],
            tilt: [-1.32, 0.0],
            rest: 1.0,
            // Up to the stars, but its face still shows in the profile picture.
            head: [-0.5, 0.6, 0.3],
            yaw: 1.05,
            lively: [0.0, 0.03, 0.0],
            face: Mien { gaze: [0.1, 0.8], brows: 0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Napping",
        Stance {
            arms: [[0.15, 0.85], [0.15, 1.1]],
            elbows: [[-0.5, 1.5], [-0.5, 1.3]],
            legs: [[0.0, 0.85], [0.0, 1.15]],
            knees: [1.2, 1.5],
            tilt: [0.0, -1.3],
            rest: 1.0,
            head: [0.12, 0.12, 0.0],
            lids: 1.0,
            lively: [0.0, 0.03, 0.0],
            ..RELAXED
        },
    ),
    (
        "Jumping",
        Stance {
            arms: [[2.35, 0.15], [2.35, 0.15]],
            elbows: [[0.25, 0.0], [0.25, 0.0]],
            legs: [[0.34, 0.25], [0.34, 0.25]],
            knees: [1.35, 1.35],
            lift: 0.42,
            head: [0.05, -0.2, 0.0],
            lively: [0.10, 0.02, 0.10],
            face: Mien { brows: 0.6, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Dancing",
        Stance {
            arms: [[1.35, 0.35], [2.05, 0.1]],
            elbows: [[-1.2, 0.5], [0.75, 0.0]],
            legs: [[0.22, 0.1], [0.26, 0.55]],
            knees: [0.1, 0.95],
            tilt: [0.0, 0.10],
            head: [-0.2, -0.02, 0.0],
            yaw: 0.22,
            lively: [0.30, 0.08, 0.05],
            face: Mien { smile: 1.0, glad: 1.0, brows: 0.4, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Running",
        Stance {
            arms: [[0.22, 0.95], [0.22, -0.85]],
            elbows: [[-0.1, 1.45], [-0.1, 1.45]],
            legs: [[0.0, -0.62], [0.0, 1.05]],
            knees: [0.95, 0.95],
            tilt: [0.2, 0.0],
            lift: 0.10,
            head: [0.0, -0.12, -0.2],
            yaw: 0.85,
            lively: [0.0, 0.02, 0.07],
            face: Mien { brows: -0.3, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Look at me",
        Stance {
            arms: [[0.75, -0.15], [1.05, 0.9]],
            elbows: [[-1.45, 0.25], [1.35, 1.0]],
            legs: [[0.0, 0.0], [0.16, 0.12]],
            head: [0.24, 0.0, 0.1],
            yaw: 0.16,
            lively: [0.05, 0.04, 0.0],
            face: Mien { smile: 1.0, brows: 0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Thank you",
        Stance {
            arms: [[0.06, 0.12], [0.06, 0.12]],
            elbows: [[-0.35, 0.4], [-0.35, 0.4]],
            tilt: [0.46, 0.0],
            legs: [[0.0, 0.46], [0.0, 0.46]],
            head: [0.0, 0.1, 0.0],
            yaw: 0.3,
            lids: 1.0,
            lively: [0.0, 0.02, 0.0],
            ..RELAXED
        },
    ),
    (
        "Waiting",
        Stance {
            arms: [[0.16, 0.78], [0.16, 0.92]],
            elbows: [[-1.42, 0.62], [-1.42, 0.55]],
            legs: [[0.0, 0.0], [0.14, 0.18]],
            head: [0.1, 0.06, 0.22],
            yaw: -0.2,
            lids: 0.3,
            lively: [0.0, 0.04, 0.0],
            face: Mien { gaze: [0.8, 0.3], brows: -0.3, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "This way",
        Stance {
            arms: [[0.75, -0.15], [1.52, 0.25]],
            elbows: [[-1.45, 0.25], [0.05, 0.05]],
            legs: [[0.1, 0.0], [0.1, 0.0]],
            head: [0.06, -0.04, 0.42],
            yaw: 0.0,
            lively: [0.03, 0.02, 0.0],
            face: Mien { gaze: [0.8, 0.1], brows: 0.5, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Strong",
        Stance {
            arms: [[1.12, 0.30], [1.12, 0.30]],
            elbows: [[-1.72, 0.42], [-1.72, 0.42]],
            legs: [[0.2, 0.05], [0.2, 0.05]],
            head: [0.0, 0.08, 0.12],
            lively: [0.10, 0.02, 0.0],
            face: Mien { brows: -0.5, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Balance",
        Stance {
            arms: [[2.72, 0.05], [2.72, 0.05]],
            elbows: [[0.42, 0.0], [0.42, 0.0]],
            legs: [[0.0, 0.0], [1.0, 1.15]],
            knees: [0.0, 1.95],
            open: 0.35,
            lids: 1.0,
            lively: [0.0, 0.03, 0.0],
            ..RELAXED
        },
    ),
    (
        "Kick",
        Stance {
            arms: [[0.55, 0.55], [0.95, -0.1]],
            elbows: [[-0.35, 1.45], [0.1, 0.9]],
            legs: [[0.05, -0.05], [0.2, 1.42]],
            knees: [0.12, 0.05],
            tilt: [-0.26, 0.0],
            head: [0.0, 0.1, -0.25],
            yaw: 0.72,
            lively: [0.0, 0.02, 0.0],
            face: Mien { brows: -0.9, smile: 1.0, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "In love",
        Stance {
            arms: [[0.18, 0.72], [0.18, 0.72]],
            elbows: [[-0.95, 1.35], [-0.95, 1.35]],
            legs: [[0.0, 0.0], [0.0, -0.22]],
            knees: [0.0, 0.85],
            head: [0.22, -0.02, 0.0],
            yaw: -0.16,
            lively: [0.03, 0.06, 0.0],
            face: Mien { glad: 1.0, brows: 0.5, ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Oh no",
        Stance {
            arms: [[1.35, 0.35], [1.35, 0.35]],
            elbows: [[2.05, 0.3], [2.05, 0.3]],
            legs: [[0.06, 0.0], [0.06, 0.0]],
            head: [0.0, 0.05, 0.0],
            lively: [0.03, 0.06, 0.0],
            face: Mien { brows: 1.0, gaze: [0.0, -0.4], ..Mien::CALM },
            ..RELAXED
        },
    ),
    (
        "Tiptoes",
        Stance {
            arms: [[0.5, -0.42], [0.5, -0.42]],
            elbows: [[-0.9, -0.2], [-0.9, -0.2]],
            legs: [[0.0, 0.0], [0.0, 0.55]],
            knees: [0.0, 0.0],
            tilt: [0.12, 0.0],
            head: [0.14, -0.04, 0.1],
            yaw: 0.5,
            lively: [0.0, 0.05, 0.0],
            face: Mien { gaze: [-0.6, 0.5], brows: 0.6, ..Mien::CALM },
            ..RELAXED
        },
    ),
];

/// What is behind the character in the profile picture.
pub const BACKDROPS: [u32; 8] =
    [0x35c6d6, 0x4f9df5, 0x9a80f5, 0xf2699a, 0xffb040, 0x74c55c, 0xe9f3f6, 0x26364d];

impl Stance {
    /// It sits or lies, so whatever else goes on only shows on its face and its head.
    pub fn is_settled(&self) -> bool {
        self.rest > 0.5
    }

    /// On the way from one to another.
    pub fn toward(&self, to: &Self, t: f32) -> Self {
        let both = |from: [[f32; 2]; 2], to: [[f32; 2]; 2]| -> [[f32; 2]; 2] {
            std::array::from_fn(|i| std::array::from_fn(|j| mix(from[i][j], to[i][j], t)))
        };
        Self {
            arms: both(self.arms, to.arms),
            elbows: both(self.elbows, to.elbows),
            legs: both(self.legs, to.legs),
            knees: std::array::from_fn(|i| mix(self.knees[i], to.knees[i], t)),
            open: mix(self.open, to.open, t),
            tilt: std::array::from_fn(|i| mix(self.tilt[i], to.tilt[i], t)),
            rest: mix(self.rest, to.rest, t),
            lift: mix(self.lift, to.lift, t),
            head: std::array::from_fn(|i| mix(self.head[i], to.head[i], t)),
            yaw: mix(self.yaw, to.yaw, t),
            lids: mix(self.lids, to.lids, t),
            lively: std::array::from_fn(|i| mix(self.lively[i], to.lively[i], t)),
            face: self.face.toward(&to.face, t),
        }
    }
}

/// How the character stands, and how it is seen.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pose {
    /// Turned to its left, in radians, on top of its stance.
    pub yaw: f32,
    /// From 0 with open eyes to 1 with closed ones.
    pub blink: f32,
    /// Whatever is lively about its stance, from -1 to 1.
    pub sway: f32,
    /// Breathing, from -1 to 1.
    pub breath: f32,
    /// From one leg to the other, from -1 to 1.
    pub lean: f32,
    /// Off the ground, and pressed together.
    pub hop: f32,
    pub squash: f32,
    /// How far hair that hangs free lags behind, in radians: forward, and to the side.
    pub swing: [f32; 2],
    /// From the whole character at 0 to its head at 1, and more for only its face.
    pub close: f32,
    /// How much of its space, from below, fades into what is behind it.
    pub fade: f32,
    pub stance: Stance,
    pub round: bool,
    /// What it shows instead of `close`: how much of the height, and what is in the middle.
    pub view: Option<(f32, f32)>,
    /// The corners of its space, in pixels.
    pub corner: f32,
}

/// Moves whatever is around a point as if the point was the middle.
pub(super) fn around([x, y, z]: V3, turn: Mat4) -> Mat4 {
    Mat4::translate(x, y, z) * turn * Mat4::translate(-x, -y, -z)
}

/// Makes a piece of the face lower along the face, which leans by `slope` there.
pub(super) fn flatten(y: f32, slope: f32, much: f32) -> Mat4 {
    if much <= 0.0 {
        // Out of sight in the middle of the head.
        return Mat4::scale(0.0);
    }
    let mut m = Mat4::IDENTITY;
    // The depth follows the height, so nothing sinks into the face or floats in front of it.
    (m.0[5], m.0[6]) = (much, slope * (much - 1.0));
    around([0.0, y, 0.0], m)
}

/// The hips with everything that a stance does to the whole character, before it is put on the ground.
pub(super) fn posed(frame: &wear::Frame, stance: &Stance, yaw: f32) -> Mat4 {
    let [ahead, side] = stance.tilt;
    let hips = [0.0, frame.hip.1, 0.0];
    Mat4::rotate_y(yaw + stance.yaw) * around(hips, Mat4::rotate_z(side) * Mat4::rotate_x(ahead))
}

/// A leg from its hip, and from its knee.
pub(super) fn leg(frame: &wear::Frame, stance: &Stance, index: usize) -> [Mat4; 2] {
    let side = index as f32 * 2.0 - 1.0;
    let [out, ahead] = stance.legs[index];
    let (x, y) = (side * frame.hip.0, frame.hip.1);
    let turn =
        Mat4::rotate_y(side * stance.open) * Mat4::rotate_z(side * out) * Mat4::rotate_x(-ahead);
    let thigh = around([x, y, 0.0], turn);
    [thigh, thigh * around([x, frame.knee, 0.0], Mat4::rotate_x(stance.knees[index]))]
}

/// How a character touches the ground.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ground {
    /// How far it moves to the side and up to rest there.
    pub(super) to: (f32, f32),
    /// Where the middle of its head is then, and the highest of its other parts.
    pub(super) head: (f32, f32),
    pub(super) top: f32,
    /// How far it goes to the sides, all of it.
    pub(super) wide: f32,
    /// Half as wide as what is close to the ground, and where the middle of that is.
    pub(super) half: f32,
    pub(super) middle: f32,
    /// From the back to the front, the same.
    pub(super) deep: f32,
    pub(super) ahead: f32,
}

impl Ground {
    pub(super) fn new(frame: &wear::Frame, neck: f32, stance: &Stance, yaw: f32) -> Self {
        let all = posed(frame, stance, yaw);
        let head = all.point([0.0, neck, 0.0]);
        let (hip, knee) = (frame.hip.1, frame.knee);
        // Balls around what can touch the ground, as thick as that is.
        let mut balls = vec![(head, 0.99), (all.point([0.0, hip + 0.06, 0.0]), 0.30)];
        let chest = frame.shoulder.1 - 0.35;
        balls.extend([-0.2, 0.2].map(|x| (all.point([x, chest, 0.0]), 0.30)));
        for index in 0..2 {
            let side = index as f32 * 2.0 - 1.0;
            let [thigh, shin] = leg(frame, stance, index).map(|leg| all * leg);
            let x = side * frame.hip.0;
            balls.push((thigh.point([x, knee, 0.0]), 0.15));
            balls.push((shin.point([x, 0.13, -0.05]), 0.13));
            balls.push((shin.point([x, 0.10, 0.28]), 0.10));
        }
        let low = balls.iter().map(|([_, y, _], r)| y - r).fold(f32::INFINITY, f32::min);
        let ends = |way: f32| {
            balls.iter().map(|([x, _, _], r)| way * x + r).fold(f32::NEG_INFINITY, f32::max)
        };
        let lying = smooth(0.2, 1.1, stance.tilt[0].abs() + stance.tilt[1].abs());
        // One that lies is in the middle of its space with all of it.
        let to = ((ends(-1.0) - ends(1.0)) / 2.0 * lying, -low * stance.rest);
        // The higher something is, the less of a shadow is under it.
        let reach = |way: [f32; 2]| {
            let far = balls.iter().map(|([x, y, z], r)| {
                let out = way[0] * (x + to.0) + way[1] * z + 0.6 * r;
                out * smooth(1.5, 0.5, y + to.1 - r)
            });
            far.fold(0.0, f32::max)
        };
        let (left, right) = (reach([-1.0, 0.0]), reach([1.0, 0.0]));
        let (back, front) = (reach([0.0, -1.0]), reach([0.0, 1.0]));
        let top = balls[1..].iter().map(|([_, y, _], r)| y + r + to.1).fold(0.0, f32::max);
        Self {
            to,
            head: (head[0] + to.0, head[1] + to.1),
            top,
            wide: (ends(1.0) + to.0).max(ends(-1.0) - to.0),
            half: (left + right) / 2.0,
            middle: (right - left) / 2.0,
            deep: (back + front) / 2.0,
            ahead: (front - back) / 2.0,
        }
    }

    pub(super) fn of(look: &Look, pose: &Pose) -> Self {
        Self::new(&wear::Frame::new(look), neck(look), &pose.stance, pose.yaw)
    }
}

/// Where the shadow of a character is.
#[derive(Debug, Clone, Copy)]
pub struct Footprint {
    /// Its middle, from the middle of the character's space: to the right, and down.
    pub at: (f32, f32),
    /// How much wider and higher it is than that of one that stands.
    pub size: (f32, f32),
}

/// `view` is what shows of the character.
pub fn footprint(look: &Look, pose: &Pose, view: (f32, f32)) -> Footprint {
    let ground = Ground::of(&sane(look), pose);
    let settled = pose.stance.rest.clamp(0.0, 1.0);
    // What is closer lies lower on the screen, because it is seen a bit from above.
    let down = ground.ahead * (0.05 + view.1.max(0.0) / FAR);
    let wide = (ground.half / 0.42).clamp(1.0, 3.2);
    let high = (ground.deep / 0.42).clamp(1.0, 2.2);
    Footprint {
        at: (ground.middle * settled, down * settled),
        size: (mix(1.0, wide, settled), mix(1.0, high, settled)),
    }
}

/// How far away the eye is. The face stays round when that is far.
pub(super) const FAR: f32 = 22.0;

/// What shows of a character in one of the poses, all of it: how much of the height, and what is in
/// the middle.
pub fn whole(look: &Look, stance: &Stance, aspect: f32, large: bool) -> (f32, f32) {
    let look = sane(look);
    let ground = Ground::new(&wear::Frame::new(&look), neck(&look), stance, 0.0);
    let (high, middle) = Focus::Whole.view(&look, aspect, large);
    let settled = smooth(0.0, 1.0, stance.rest);
    let (room, below) = if large { (1.35, 0.42) } else { (0.62, 0.14) };
    let top = (ground.head.1 + 1.0).max(ground.top);
    let across = 2.0 * ground.wide.max(1.2) + if large { 1.6 } else { 0.8 };
    let least = top + room + below;
    let own = least.max(across / aspect.max(0.1)).min(high);
    // What is left over in a narrow space is above and below it.
    (
        mix(high, own, settled),
        mix(middle, own / 2.0 - below - (own - least).max(0.0) / 2.0, settled),
    )
}

/// How much of the height shows, and what is in its middle.
pub(super) fn framed(aspect: f32, close: f32, neck: f32) -> (f32, f32) {
    // Room for the highest hat on the tallest head.
    let whole = 5.3;
    let least = mix(whole, 3.3, close);
    // A narrow space shows as much from side to side.
    let high = least * (0.84 / aspect).max(1.0);
    let middle = mix(whole / 2.0 - 0.12, neck + 0.14, close.min(1.0))
        // The feet stay on the ground when there is room to spare above.
        + (high - least) / 2.0 * (1.0 - close.min(1.0));
    (high, middle)
}

/// Where the middle of a character's head is.
pub(super) fn neck(look: &Look) -> f32 {
    wear::Frame::new(look).top + 0.93 * SKULLS[usize::from(look[FACE])].high
}

/// Above the hair and any hat of a standing character.
pub fn over(look: &Look) -> f32 {
    neck(&sane(look)) + 2.0
}

/// What a pose shows of a character in a space: how much of the height, and what is in the middle.
pub fn seen(look: &Look, area: Rect, pose: &Pose) -> (f32, f32) {
    let look = sane(look);
    pose.view.unwrap_or_else(|| {
        let head = neck(&look);
        let (high, middle) = framed(area.w / area.h.max(1.0), pose.close, head);
        (high, middle + pose.close.min(1.0) * (Ground::of(&look, pose).head.1 - head))
    })
}

impl Focus {
    /// The same for a page of the maker: in a small picture, or on the large screen, where there is
    /// room for more around it.
    pub fn view(self, look: &Look, aspect: f32, large: bool) -> (f32, f32) {
        let look = sane(look);
        let head = neck(&look);
        let tall = wear::Frame::new(&look).tall;
        // How high it is, how wide, and where its middle is.
        let (high, wide, middle): (f32, f32, f32) = if large {
            match self {
                Self::Whole => (5.5, 3.6, 2.42),
                Self::Clothes => (4.7, 3.0, 2.06),
                Self::Legs => (3.4, 2.6, 1.42),
                Self::Feet => (2.7, 2.3, 1.08),
                Self::Hair | Self::Hat => (3.9, 3.1, head + 0.1),
                Self::Head | Self::Beard => (3.5, 2.8, head - 0.05),
                _ => (2.7, 2.3, head - 0.06),
            }
        } else {
            match self {
                Self::Whole => (5.3, 2.9, 2.53),
                Self::Clothes => (2.55, 2.3, 1.02 * tall),
                Self::Legs => (1.62, 1.5, 0.70),
                Self::Feet => (0.98, 0.98, 0.38),
                Self::Hair => (3.4, 3.0, head + 0.06),
                Self::Hat => (3.5, 3.0, head + 0.38),
                Self::Head => (2.75, 2.5, head),
                Self::Beard => (2.2, 2.2, head - 0.42),
                Self::Face => (1.95, 1.95, head - 0.14),
                Self::Eyes => (1.45, 1.45, head + 0.08),
                Self::Nose => (1.35, 1.35, head - 0.16),
                Self::Mouth => (1.35, 1.35, head - 0.46),
            }
        };
        (high.max(wide / aspect.max(0.1)), middle)
    }
}

/// What a finger is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Head,
    Belly,
    Hand,
    Feet,
}

/// The part of a standing character that is under a finger, when it shows in `area`.
pub fn part_at(look: &Look, area: Rect, view: (f32, f32), (x, y): (f32, f32)) -> Option<Part> {
    let look = sane(look);
    let wear::Frame { tall, wide, top, .. } = wear::Frame::new(&look);
    let skull = SKULLS[usize::from(look[FACE])];
    let neck = top + 0.93 * skull.high;
    let (high, middle) = view;
    let unit = high / area.h.max(1.0);
    let (cx, cy) = area.center();
    let (away, up) = (((x - cx) * unit).abs(), middle - (y - cy) * unit);
    // Fingers are thick, so there is some room around everything.
    if up > neck + skull.high + 0.7 || up < -0.35 {
        None
    } else if up > top {
        (away < skull.wide + 0.4).then_some(Part::Head)
    } else if up < 0.75 * tall {
        (away < 0.75 * wide).then_some(Part::Feet)
    } else if away < 0.42 * wide {
        Some(Part::Belly)
    } else {
        (away < 1.4).then_some(Part::Hand)
    }
}

/// How the lamp above on the left sees a character. It looks at what is in the middle.
pub(super) fn lamp(middle: f32, reach: f32) -> Mat4 {
    let toward = unit(LAMP);
    let side = unit([toward[2], 0.0, -toward[0]]);
    let up = [
        toward[1] * side[2] - toward[2] * side[1],
        toward[2] * side[0] - toward[0] * side[2],
        toward[0] * side[1] - toward[1] * side[0],
    ];
    let mut m = Mat4::IDENTITY;
    for (row, (way, size)) in [(side, reach), (up, reach), (toward, -5.0)].into_iter().enumerate() {
        (0..3).for_each(|i| m.0[4 * i + row] = way[i] / size);
        m.0[12 + row] = -way[1] * middle / size;
    }
    m
}

/// Where the light comes from: to the right, up, and toward the player.
pub const LAMP: V3 = [-0.40, 0.66, 0.636];

/// Puts a character into a part of the screen.
pub fn figure(model: &Arc<Model>, area: Rect, pose: Pose) -> Figure {
    let Pose { yaw, blink, sway, breath, lean, hop, squash, swing, fade, stance, round, .. } = pose;
    let stretch = |x: f32, y: f32| {
        let mut m = Mat4::IDENTITY;
        (m.0[0], m.0[5], m.0[10]) = (x, y, x);
        m
    };
    let face = stance.face;
    let frame = &model.frame;
    let ground = Ground::new(frame, model.neck, &stance, yaw);
    let up = hop + stance.lift + stance.lively[2] * (0.5 + 0.5 * sway);
    let legs = Mat4::translate(ground.to.0, ground.to.1 + up, 0.0)
        * posed(frame, &stance, yaw)
        * stretch(1.0 + 0.4 * squash, 1.0 - squash);
    let hips = [0.0, frame.hip.1, 0.0];
    // The hips move to one side and the chest stays above the feet.
    let body = legs
        * around(hips, Mat4::rotate_z(-0.045 * lean))
        * around(hips, stretch(1.0 + 0.006 * breath, 1.0 + 0.008 * breath));
    let [side, down, turn] = stance.head;
    let head = body
        * Mat4::translate(0.0, model.neck, 0.0)
        * Mat4::rotate_z(side + (0.02 + stance.lively[1]) * sway.mul_add(0.7, 0.3 * breath))
        * Mat4::rotate_z(0.05 * lean)
        * Mat4::rotate_y(turn)
        * Mat4::rotate_x(down);
    let glad = (2.0 * face.glad - 1.0).max(0.0);
    // Lids that stay closed become a soft line. That is the last bit of their way.
    let shut = smooth(0.8, 1.0, stance.lids) * (1.0 - 2.0 * face.glad).max(0.0);
    let open = (1.0 - 0.9 * blink.max(stance.lids)) * (1.0 - 2.0 * face.glad).max(0.0);
    let open = if shut > 0.0 { open * (1.0 - 2.0 * shut).max(0.0) } else { open };
    let shut = (2.0 * shut - 1.0).max(0.0);
    let lids = head * flatten(model.eyes, model.slopes[0], open);
    let [left, up] = face.gaze;
    // The eyes turn around the middle of the head, so they stay on it.
    let gaze = lids * Mat4::rotate_y(0.034 * left) * Mat4::rotate_x(-0.024 * up);
    let brows = head
        * Mat4::rotate_x(-0.055 * face.brows - 0.03 * face.glad + 0.03 * blink)
        * Mat4::translate(0.0, 0.0, 0.004 * model.brows);
    let wide = (2.0 * face.smile - 1.0).max(0.0);
    let arm = |index: usize| {
        let side = index as f32 * 2.0 - 1.0;
        let [out, ahead] = stance.arms[index];
        // The hand that is up moves the most.
        let moved = stance.lively[0] * sway * (out - 0.3).clamp(0.0, 1.0);
        let [bent, reach] = stance.elbows[index];
        let (x, y) = (side * frame.shoulder.0, frame.shoulder.1);
        // It was sculpted out to the side, and first comes down from there.
        let down = Mat4::rotate_z(-side * frame.rest) * Mat4::translate(-x, -y, 0.0);
        let arm = body
            * Mat4::translate(x, y, 0.0)
            * Mat4::rotate_z(side * (out + 0.03 * breath + 0.35 * moved))
            * Mat4::rotate_x(-ahead);
        let bend = Mat4::rotate_z(side * (bent + moved)) * Mat4::rotate_x(-reach);
        let fore = arm * around([0.0, -frame.elbow, 0.0], bend);
        [arm * down, fore * down]
    };
    let leg = |index: usize| {
        let [thigh, shin] = leg(frame, &stance, index).map(|leg| legs * leg);
        [thigh, shin, shin]
    };
    let [[left_arm, left_fore], [right_arm, right_fore]] = [arm(0), arm(1)];
    let [[left_thigh, left_shin, left_foot], [right_thigh, right_shin, right_foot]] =
        [leg(0), leg(1)];
    // Halfway between both legs, and not further apart than they are.
    let ahead = (stance.legs[0][1] + stance.legs[1][1]) / 2.0;
    // On one that sits upright it lies around the hips, as high as they are.
    let lies = smooth(0.2, 1.1, stance.tilt[0].abs() + stance.tilt[1].abs());
    let sits = stance.rest * (1.0 - lies);
    let high = ((frame.hip.1 + ground.to.1 - 0.02) / frame.hip.1).clamp(0.1, 1.0);
    let mut flat = Mat4::IDENTITY;
    flat.0[5] = mix(1.0, high, sits);
    (flat.0[0], flat.0[10]) = (mix(1.34, 1.0, flat.0[5]), mix(1.6, 1.0, flat.0[5]));
    let turn = Mat4::rotate_x(-ahead * (1.0 - sits));
    let lap = legs * around([0.0, frame.hip.1, 0.0], turn * flat);
    let tail = head * around(model.tail, Mat4::rotate_x(swing[0]) * Mat4::rotate_z(swing[1]));
    let far = FAR;
    let aspect = area.w / area.h.max(1.0);
    // Close to it, its head is in the middle wherever the pose has it.
    let near = if pose.view.is_none() { pose.close.min(1.0) } else { 0.0 };
    let aside = near * ground.head.0;
    let (high, middle) = pose.view.unwrap_or_else(|| framed(aspect, pose.close, model.neck));
    let middle = middle + near * (ground.head.1 - model.neck);
    let fov = 2.0 * (high / 2.0 / far).atan();
    let view = Mat4::perspective(fov, aspect, far - 6.0, far + 6.0)
        * Mat4::translate(0.0, 0.0, -far)
        * Mat4::rotate_x(0.05)
        * Mat4::translate(-aside, -middle, 0.0);
    let mut bones = [Mat4::IDENTITY; BONES];
    for (bone, at) in [
        (BODY, body),
        (HEAD, head),
        (LIDS, lids),
        (ARMS[0], left_arm),
        (ARMS[1], right_arm),
        (FORES[0], left_fore),
        (FORES[1], right_fore),
        (LEGS, legs),
        (GAZE, gaze),
        (FOREHEAD, brows),
        (MOUTHS, head * flatten(model.mouth, model.slopes[1], (1.0 - 2.0 * face.smile).max(0.0))),
        (SMILE, head * flatten(model.mouth, model.slopes[1], wide)),
        (GLAD, head * flatten(model.eyes, model.slopes[0], glad)),
        (TAIL, tail),
        (THIGHS[0], left_thigh),
        (THIGHS[1], right_thigh),
        (SHINS[0], left_shin),
        (SHINS[1], right_shin),
        (FEET[0], left_foot),
        (FEET[1], right_foot),
        (LAP, lap),
        (SHUT, head * flatten(model.eyes, model.slopes[0], shut)),
    ] {
        bones[bone] = at;
    }
    // Close to the face the shadows can be as fine as the face is large.
    let near = match pose.view {
        Some((high, middle)) => smooth(4.6, 3.4, high) * smooth(2.0, 2.6, middle),
        None => pose.close.min(1.0),
    };
    let lamp = lamp(mix(2.35, ground.head.1.max(1.2), near), mix(3.0, 2.0, near));
    let corner = if round { area.w.min(area.h) / 2.0 } else { pose.corner };
    Figure {
        model: model.clone(),
        area,
        bones,
        view,
        lamp,
        fade: fade * area.h,
        corner,
        clip: area,
    }
}
