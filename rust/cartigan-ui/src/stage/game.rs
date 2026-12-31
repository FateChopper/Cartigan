//! Split from `stage.rs` so this part can be read on its own.

use super::*;

/// A game on the lower screen that fits into a square of `size` pixels.
#[expect(clippy::too_many_arguments, reason = "each one is part of where and how it stands")]
pub fn game(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    place: (f32, f32),
    size: f32,
    turn: [f32; 3],
    opacity: f32,
    detail: Detail,
) {
    cart(app, p, Cart::Game(index), place, size, turn, opacity, detail);
}

/// The same for a game or an app.
#[expect(clippy::too_many_arguments, reason = "each one is part of where and how it stands")]
pub fn cart(
    app: &mut App,
    p: &mut Painter,
    cart: Cart,
    place: (f32, f32),
    size: f32,
    turn: [f32; 3],
    opacity: f32,
    detail: Detail,
) {
    let (camera, at) = fitted(place, size);
    let solid = if let Cart::Game(index) = cart { app.solid(index) } else { 1.0 };
    let pose = Pose { opacity: opacity * solid, ..Pose::at(at, turned(turn)) };
    if pose.opacity <= 0.003 {
        return;
    }
    let mut object = p.object(camera);
    object.opacity = pose.opacity;
    // Letters of less than 7 pixels are only noise, and there can be many.
    let make = Make { words: 12.5 * camera.scale >= 7.0, ..REAL };
    put_cart(app, p, &mut object, cart, (pose.matrix(&CART), 0.0), detail, make);
    p.finish(object);
}

/// Where a cartridge or disc of that size is seen from the front, and how round its corners are.
pub fn outline(app: &App, cart: Cart, (x, y): (f32, f32), size: f32) -> (Rect, f32) {
    let scale = size / CART.size.1;
    let (Rect { x: left, y: top, w, h }, round) = cart.outline(app);
    (Rect::new(x + left * scale, y + top * scale, w * scale, h * scale), round * scale)
}

/// A cartridge or disc of that size without any depth, for the smallest places and for pages where
/// objects can't be on top. `tilt` is in radians around its middle.
pub fn flat(
    app: &mut App,
    p: &mut Painter,
    cart: Cart,
    (x, y): (f32, f32),
    size: f32,
    tilt: f32,
    alpha: f32,
) {
    let scale = size / CART.size.1;
    let (key, image, system) = match cart {
        Cart::Game(index) => {
            let system = app.games[index].system.clone();
            (app.small_key(index), app.small_art(index), system)
        }
        Cart::App(index) => {
            let key = format!("app:{}", app.apps[index].package);
            (key, app.app_icon(index), String::new())
        }
    };
    let print = image.as_deref().map(Print::of).or_else(|| p.kept(&key));
    let (sin, cos) = tilt.sin_cos();
    // `place` is measured from the middle of its shape.
    let turned = |place: Rect| {
        let (left, down) = (place.center().0 * scale, place.center().1 * scale);
        let (w, h) = (place.w * scale, place.h * scale);
        let middle = (x + left * cos - down * sin, y + left * sin + down * cos);
        Rect::new(middle.0 - w / 2.0, middle.1 - h / 2.0, w, h)
    };
    let (whole, round) = cart.outline(app);
    let depth = size / 90.0;
    if cart.die(app).is_disc() {
        let round_one = |share: f32| turned(whole.scaled(share));
        let silver = Color::hex(0xd3dae0);
        p.card(round_one(1.0), round * scale, tilt, silver.alpha(alpha), depth);
        p.tilted_art(
            &key,
            image.as_ref(),
            round_one(PRINT.1),
            PRINT.1 * round * scale,
            tilt,
            alpha,
        );
        p.fill(round_one(0.3), 0.3 * round * scale, silver.alpha(alpha));
        p.fill(round_one(0.13), 0.13 * round * scale, Color::hex(0x5b636c).alpha(alpha));
        return;
    }
    let shell = Shell::of(cart.die(app));
    let inks = print.map(|print| print.inks);
    let dye = if let Cart::Game(index) = cart { app.finish_of(index) } else { 0 };
    let (plastic, _) = finish(dye, plastic(&system), inks);
    p.card(turned(whole), round * scale, tilt, plastic.alpha(alpha), depth);
    let ([x, y, ..], [left, top, w, h]) = (shell.body, shell.label);
    let label = Rect::new(x + left - CART.origin[0], y + top - CART.origin[1], w, h);
    let mut round = shell.round;
    let label = if let Cart::App(_) = cart {
        round = 24.0;
        let side = 0.94 * w.min(h);
        let (x, y) = label.center();
        Rect::new(x - side / 2.0, y - side / 2.0, side, side)
    } else {
        label
    };
    p.tilted_art(&key, image.as_ref(), turned(label), round * scale, tilt, alpha);
}

/// The light around what is chosen, in the shape of the thing itself. `at` is where that is seen.
/// It lies behind it, so it may never be where nothing covers its middle. `share` is how far it has
/// come out.
pub fn halo(
    p: &mut Painter,
    c: f32,
    (at, round): (Rect, f32),
    color: Color,
    alpha: f32,
    share: f32,
) {
    let (c, alpha) = (c * share, alpha * share.sqrt());
    if alpha <= 0.0 {
        return;
    }
    let ring = |out: f32| (at.inset(-out * c), round + out * c);
    if p.is_paper() {
        for (out, wide, color) in [(7.0, 5.0, color), (2.6, 2.6, papercraft::CREAM)] {
            let (rect, round) = ring(out);
            p.stroke(rect, round, wide * c, color.alpha(alpha));
        }
        return;
    }
    let (rect, round) = ring(7.0);
    p.soft(rect, round, 14.0 * c, color.alpha(0.55 * alpha));
    // Lines, because a disc has a hole.
    for (out, wide, shown) in [(5.4, 6.0, 0.35), (4.4, 5.0, 1.0)] {
        let (rect, round) = ring(out);
        p.stroke(rect, round, wide * c, color.alpha(shown * alpha));
    }
}

/// The shell of a game that isn't a disc. All measures are in the units of its shape, and from the
/// corner of the body for everything on it.
pub(super) struct Shell {
    /// Left, top, width and height of the body.
    pub(super) body: [f32; 4],
    pub(super) depth: f32,
    /// From the upper left one clockwise. Those below zero are cut off.
    pub(super) corners: [f32; 4],
    /// The recess for the label, and how round it is.
    pub(super) label: [f32; 4],
    pub(super) round: f32,
    pub(super) ribs: Ribs,
    /// Middle, baseline and size of the system's name in the plastic. Without one it is printed
    /// at the top of the label.
    pub(super) name: Option<(f32, f32, f32)>,
    /// Another part, a little further back, with its own corners.
    pub(super) part: Option<([f32; 4], [f32; 4])>,
    /// The recess for the name.
    pub(super) inlay: Option<[f32; 4]>,
    /// Middles of the screws in the lower end of its back, as shares of its width.
    pub(super) behind: &'static [f32],
}

impl Shell {
    pub(super) fn of(kind: Die) -> Self {
        // Everything stands on the same line.
        let body = |w: f32, h: f32| [CART.origin[0] - w / 2.0, 235.0 - h, w, h];
        let plain = Self {
            body: body(196.0, 230.0),
            depth: 34.0,
            corners: [12.0, 12.0, 7.0, 7.0],
            label: [13.0, 13.0, 170.0, 152.0],
            round: 7.0,
            ribs: Ribs::Pair([14.0, 178.0, 44.0, 38.0]),
            name: Some((98.0, 203.0, 14.0)),
            part: None,
            inlay: None,
            behind: &[0.08, 0.92],
        };
        match kind {
            Die::Standard | Die::Disc => plain,
            Die::App => Self {
                body: body(208.0, 222.0),
                depth: 26.0,
                corners: [12.0, -24.0, 12.0, 12.0],
                label: [15.0, 15.0, 178.0, 166.0],
                round: 9.0,
                ribs: Ribs::Pair([15.0, 192.0, 58.0, 18.0]),
                name: None,
                behind: &[],
                ..plain
            },
            Die::Pocket => Self {
                body: body(204.0, 216.0),
                depth: 27.0,
                corners: [6.0, 6.0, 8.0, 8.0],
                label: [23.0, 42.0, 158.0, 142.0],
                round: 8.0,
                ribs: Ribs::Pair([10.0, 10.0, 52.0, 23.0]),
                name: Some((102.0, 26.0, 12.5)),
                part: Some(([0.0, -14.0, 190.0, 40.0], [8.0; 4])),
                inlay: Some([66.0, 10.0, 72.0, 23.0]),
                behind: &[0.5],
            },
            Die::Advance => Self {
                body: body(218.0, 144.0),
                depth: 32.0,
                corners: [12.0, 12.0, 7.0, 7.0],
                label: [15.0, 27.0, 188.0, 102.0],
                round: 7.0,
                ribs: Ribs::Pair([14.0, 9.0, 56.0, 10.0]),
                name: Some((109.0, 18.2, 11.5)),
                part: Some(([-10.0, 5.0, 238.0, 84.0], [15.0, 15.0, 10.0, 10.0])),
                inlay: Some([74.0, 6.0, 70.0, 16.0]),
                behind: &[0.5],
            },
            Die::Ds | Die::Tab => Self {
                body: body(206.0, 218.0),
                depth: 23.0,
                corners: [9.0, 9.0, -20.0, 9.0],
                label: [11.0, 11.0, 184.0, 176.0],
                round: 7.0,
                ribs: Ribs::Contacts([22.0, 172.0, 162.0, 34.0]),
                name: None,
                part: (kind == Die::Tab).then_some(([190.0, 16.0, 25.0, 34.0], [5.0; 4])),
                behind: &[],
                ..plain
            },
            Die::Switch => Self {
                body: body(160.0, 235.0),
                depth: 24.0,
                corners: [12.0; 4],
                label: [11.0, 11.0, 138.0, 192.0],
                round: 7.0,
                ribs: Ribs::Contacts([20.0, 186.0, 120.0, 36.0]),
                name: None,
                behind: &[],
                ..plain
            },
            Die::Tower => Self {
                body: body(206.0, 228.0),
                depth: 30.0,
                corners: [5.0; 4],
                label: [54.0, 11.0, 140.0, 164.0],
                round: 4.0,
                ribs: Ribs::Front([11.0, 11.0, 32.0, 164.0]),
                name: Some((103.0, 212.0, 13.0)),
                ..plain
            },
            Die::Super => Self {
                body: body(240.0, 156.0),
                depth: 34.0,
                corners: [16.0, 16.0, 7.0, 7.0],
                label: [44.0, 11.0, 152.0, 110.0],
                round: 6.0,
                ribs: Ribs::Pair([10.0, 22.0, 24.0, 99.0]),
                name: Some((120.0, 143.0, 13.0)),
                behind: &[],
                ..plain
            },
            Die::Arch => Self {
                body: body(232.0, 158.0),
                depth: 38.0,
                corners: [54.0, 54.0, 9.0, 9.0],
                label: [31.0, 14.0, 170.0, 110.0],
                round: 20.0,
                ribs: Ribs::None,
                name: Some((116.0, 145.5, 12.0)),
                inlay: Some([78.0, 131.0, 76.0, 20.0]),
                ..plain
            },
            Die::Mega => Self {
                body: body(236.0, 152.0),
                depth: 32.0,
                corners: [32.0, 32.0, 8.0, 8.0],
                label: [22.0, 13.0, 192.0, 104.0],
                round: 13.0,
                ribs: Ribs::Pair([22.0, 126.0, 44.0, 15.0]),
                name: Some((118.0, 138.0, 12.5)),
                ..plain
            },
            Die::Card => Self {
                body: body(148.0, 234.0),
                depth: 6.0,
                corners: [9.0; 4],
                label: [9.0, 9.0, 130.0, 168.0],
                round: 5.0,
                ribs: Ribs::Contacts([11.0, 192.0, 126.0, 32.0]),
                name: Some((74.0, 212.0, 13.0)),
                behind: &[],
                ..plain
            },
            Die::Lip => Self {
                body: body(206.0, 216.0),
                depth: 10.0,
                corners: [16.0, 16.0, 8.0, 8.0],
                label: [13.0, 32.0, 180.0, 144.0],
                ribs: Ribs::Contacts([16.0, 176.0, 174.0, 32.0]),
                name: Some((103.0, 201.0, 13.0)),
                behind: &[],
                ..plain
            },
            Die::Block => Self {
                body: body(196.0, 232.0),
                corners: [7.0, 7.0, 5.0, 5.0],
                label: [12.0, 12.0, 172.0, 158.0],
                round: 5.0,
                ribs: Ribs::Front([12.0, 180.0, 172.0, 17.0]),
                name: Some((98.0, 218.0, 14.0)),
                ..plain
            },
            Die::Gear => Self {
                body: body(204.0, 210.0),
                depth: 31.0,
                corners: [10.0, 10.0, 7.0, 7.0],
                label: [20.0, 16.0, 164.0, 126.0],
                ribs: Ribs::Pair([20.0, 158.0, 38.0, 36.0]),
                name: Some((102.0, 180.0, 12.0)),
                inlay: Some([66.0, 163.0, 72.0, 26.0]),
                behind: &[0.5],
                ..plain
            },
            Die::Bar => Self {
                body: body(226.0, 184.0),
                label: [18.0, 28.0, 190.0, 114.0],
                ribs: Ribs::Pair([18.0, 151.0, 50.0, 21.0]),
                name: Some((113.0, 167.0, 13.0)),
                part: Some(([4.0, -12.0, 218.0, 30.0], [14.0; 4])),
                ..plain
            },
        }
    }
}

pub(super) fn any_game(
    app: &mut App,
    p: &mut Painter,
    camera: Camera,
    index: usize,
    pose: Pose,
    detail: Detail,
) {
    let pose = Pose { opacity: pose.opacity * app.solid(index), ..pose };
    if pose.opacity <= 0.003 {
        return;
    }
    let mut object = p.object(camera);
    object.opacity = pose.opacity;
    put_game(app, p, &mut object, index, pose, detail);
    p.finish(object);
}

/// Adds a large game to an object, so that the rest of it can cover some of the game.
pub(crate) fn game_into(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    pose: Pose,
    detail: Detail,
) {
    put_game(app, p, object, index, pose, detail);
}

/// The game's picture for screens of these shapes: where it is, the parts of it that fill them, and
/// two colors for a game without one.
pub(crate) fn screens(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    aspects: [f32; 2],
) -> (Option<usize>, [[f32; 4]; 2], [Color; 2]) {
    let [from, _, _, to] = strip(&app.games[index].system);
    let Some(image) = app.game_art(index, false) else { return (None, [[0.0; 4]; 2], [from, to]) };
    p.picture(p.game_slot, Some(&image));
    (Some(p.game_slot), aspects.map(|aspect| crop(&image, aspect)), [from, to])
}

/// The cover of the game on a screen, as bright as `lit`. `at` is its corner.
pub(crate) fn cover_on(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    at: &Mat4,
    size: (f32, f32),
    index: usize,
    lit: f32,
) {
    if let Some(image) = app.game_art(index, false) {
        p.picture(p.game_slot, Some(&image));
        let layer = LAYER_PICTURE + p.game_slot;
        let paint = Paint::Raw { layer, uv: crop(&image, size.0 / size.1), radius: 3.0 };
        p.plane(object, at, size, true, paint, Color::WHITE.alpha(lit));
    } else {
        let [from, _, _, to] = strip(&app.games[index].system);
        p.plane(object, at, size, true, Paint::Fill(from, to, 3.0), Color::WHITE.alpha(lit));
    }
}

pub(super) fn put_game(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    pose: Pose,
    detail: Detail,
) {
    put_cart(app, p, object, Cart::Game(index), (pose.matrix(&CART), pose.z), detail, REAL);
}

/// Adds a cartridge or disc to an object. `at` takes it from the units of its shape to the screen,
/// and `z` is how far its middle is in front.
pub(super) fn put_cart(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    cart: Cart,
    (at, z): (Mat4, f32),
    detail: Detail,
    make: Make,
) {
    let kind = cart.die(app);
    if let (Cart::Game(index), true) = (cart, kind.is_disc()) {
        return disc(app, p, object, index, (at, z), detail, make);
    }
    let (small, cell) = (detail == Detail::Small, detail.is_cell());
    let mut shell = Shell::of(kind);
    let deep = shell.depth;
    shell.depth *= make.thin;
    let (system, title, cover, wear, dye);
    match cart {
        Cart::Game(index) => {
            system = app.games[index].system.clone();
            title = app.names[index].clone();
            cover = app.cover_of(p, index, cell);
            wear = if small { 0.0 } else { app.wear_of(index) };
            dye = app.finish_of(index);
        }
        Cart::App(index) => {
            (system, wear, dye) = (String::new(), 0.0, 0);
            title = app.apps[index].label.clone();
            let key = format!("app:{}", app.apps[index].package);
            cover = Cover::of(p, app.app_art(index, cell), key, cell);
        }
    }
    let inks = cover.as_ref().map(|cover| cover.print.inks);
    let (color, matter) = finish(dye, plastic(&system), inks);
    let half = shell.depth / 2.0;
    let [x, y, w, h] = shell.body;
    if matter == Matter::Clear && !small && shell.depth > 16.0 {
        // The board inside, with its chips.
        let board = Soft {
            depth: 4.0,
            radius: 6.0,
            edge: 1.0,
            color: Color::hex(0x1f7a52),
            gloss: 0.5,
            ..Soft::PLAIN
        };
        let middle = at * Mat4::translate(x + 24.0, y + 26.0, 0.0);
        p.puff(object, &middle, (w - 48.0, h - 34.0), board);
        let chip = Soft { depth: 5.0, radius: 2.5, color: Color::hex(0x23272e), ..board };
        for (left, top, wide, tall) in
            [(0.3, 0.24, 0.4, 0.24), (0.14, 0.62, 0.26, 0.16), (0.56, 0.6, 0.3, 0.2)]
        {
            for back in [false, true] {
                let z = if back { -4.0 } else { 5.0 };
                let spot = middle * Mat4::translate(left * (w - 48.0), top * (h - 34.0), z);
                p.puff(object, &spot, (wide * (w - 48.0), tall * (h - 34.0)), chip);
            }
        }
    }
    let soft = Soft { depth: shell.depth, radius: 0.0, edge: 3.6, color, gloss: 0.8, matter, wear };
    let corner = at * Mat4::translate(x, y, half);
    p.shell(object, &corner, kind, [w, h, deep], soft);
    // Only the piece in the middle has a back, because there is one place for its picture.
    let seen = match (cart, app.piece) {
        (Cart::Game(index), Piece::Game(piece)) => Some(index).filter(|index| *index == piece),
        _ => None,
    };
    let seen = seen.filter(|_| detail == Detail::Full && at.0[10] < 0.0);
    let back = seen.map(|index| {
        let below = back_edge(&shell);
        let room = (w - 28.0, h - 28.0 - below);
        let image = app.back_cover(index);
        let blank = ((room.0 - 96.0) / 2.0, (room.1 - 96.0) / 2.0, 96.0, 96.0);
        let (left, top, wide, tall) = image.as_ref().map_or(blank, |image| contain(image, room));
        (image, [left + 14.0, top + 14.0, wide, tall])
    });
    let round = if back.is_some() { BACK_ROUND } else { shell.round };
    let [left, top, wide, tall] = shell.label;
    object.over = Some(half + z);
    if let Some((middle, base, px)) = shell.name.filter(|_| make.words) {
        let text = short_name(&system).to_uppercase();
        // Between the ribs, however long it is.
        let room = match shell.ribs {
            Ribs::Pair([x, y, wide, tall]) if y < base && base < y + tall => w - 2.0 * (x + wide),
            _ => w,
        };
        let room = shell.inlay.map_or(room, |[_, _, wide, _]| room.min(wide));
        let px = px * ((room - 14.0) / p.fonts.width(px, &text).max(1.0)).min(1.0);
        engrave(p, object, corner, (middle, base, px), color, &text);
    }
    let mouth = corner * Mat4::translate(left + wide / 2.0, top + tall / 2.0, 0.0);
    object.well = Some(Well { at: mouth, size: (wide, tall), round });
    let front = corner * Mat4::translate(left + GAP, top + GAP, -WELL);
    let size = (wide - 2.0 * GAP, tall - 2.0 * GAP);
    if kind == Die::App {
        sticker(p, object, front, size, cover.as_ref());
    } else {
        let words = (shell.name.is_none(), make.words);
        label(p, object, front, size, (&system, &title), cover.as_ref(), words);
    }
    object.well = None;
    if let Some((image, [left, top, wide, tall])) = back {
        let rear = at * Mat4::translate(x + left + wide, y + top, -half) * BEHIND;
        object.over = Some(z - half);
        // The recess is there for prints of any shape, so paper fills the rest of it.
        let below = back_edge(&shell);
        let whole = (w - 28.0, h - 28.0 - below);
        let sheet = at * Mat4::translate(x + w - 14.0, y + 14.0, -half) * BEHIND;
        let middle = sheet * Mat4::translate(whole.0 / 2.0, whole.1 / 2.0, 0.0);
        object.well = Some(Well { at: middle, size: whole, round });
        let paper = Color::hex(0xe9e7e1);
        let ground = sheet * Mat4::translate(GAP, GAP, 0.1 - WELL);
        let size = (whole.0 - 2.0 * GAP, whole.1 - 2.0 * GAP);
        p.plane(object, &ground, size, true, Paint::Fill(paper, paper, 0.0), paper);
        let middle = rear * Mat4::translate(wide / 2.0, tall / 2.0, 0.0);
        object.well = Some(Well { at: middle, size: (wide, tall), round });
        reverse(p, object, rear, (wide, tall), &system, image.as_ref());
        object.well = None;
    }
    object.over = None;
}

/// How much of the back of a shell is under the place for its print.
pub(super) fn back_edge(shell: &Shell) -> f32 {
    match shell.ribs {
        Ribs::Contacts([_, top, ..]) => shell.body[3] - top,
        _ if shell.behind.is_empty() => 0.0,
        _ => 14.0,
    }
}

/// Turns what looks out of the front around, so that it looks out of the back.
pub(super) const BEHIND: Mat4 = {
    let mut turn = Mat4::IDENTITY;
    (turn.0[0], turn.0[10]) = (-1.0, -1.0);
    turn
};

/// Letters that the mold left in the plastic: their lower edges catch the light.
pub(super) fn engrave(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    (middle, base, px): (f32, f32, f32),
    plastic: Color,
    text: &str,
) {
    let left = middle - p.fonts.width(px, text) / 2.0;
    let light = plastic.mix(Color::WHITE, 0.42);
    let dark = plastic.mix(Color::BLACK, 0.46);
    for (down, color) in [(0.7, light), (0.0, dark)] {
        let at = at * Mat4::translate(0.0, down, 0.1);
        p.plane_text(object, &at, px, left, base, color, text);
    }
}

/// The part of a picture that fills a space, from what has its name on it.
pub(super) fn crop(image: &Image, aspect: f32) -> [f32; 4] {
    let [left, top, right, bottom] = fill(image, aspect);
    // As for the small ones: at the end of a printed label, and near the top of a box.
    let shift = top * if image.printed { 1.0 } else { -0.4 };
    [left, top + shift, right, bottom + shift]
}

/// The picture on a cartridge or disc.
pub(super) struct Cover {
    pub(super) print: Print,
    /// Its pixels, unless only the graphics chip still has them.
    pub(super) image: Option<Arc<Image>>,
    /// Its name among the small pictures, for a small one.
    pub(super) key: Option<String>,
}

impl Cover {
    /// `key` is the name of the small picture. After a game it can be on the graphics chip alone,
    /// and then that is what shows until the pixels are back.
    pub(super) fn of(
        p: &mut Painter,
        image: Option<Arc<Image>>,
        key: String,
        cell: bool,
    ) -> Option<Self> {
        let key = (cell || image.is_none()).then_some(key);
        let print = match (&image, &key) {
            (Some(image), _) => Print::of(image),
            (None, Some(key)) => p.kept(key)?,
            (None, None) => return None,
        };
        Some(Self { print, image, key })
    }
}

/// A cover that fills a space.
pub(super) fn print(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    (w, h): (f32, f32),
    cover: &Cover,
) {
    let paint = match (&cover.key, &cover.image) {
        // A small one from the atlas.
        (Some(key), image) => p.art_paint(key, image.as_ref(), w / h, 0.0),
        (None, Some(image)) => {
            p.picture(p.game_slot, Some(image));
            let layer = LAYER_PICTURE + p.game_slot;
            Some(Paint::Raw { layer, uv: crop(image, w / h), radius: 0.0 })
        }
        (None, None) => None,
    };
    if let Some(paint) = paint {
        p.plane(object, &at, (w, h), true, paint, Color::WHITE);
    }
}

/// How round the recess for the print on the back is.
pub(super) const BACK_ROUND: f32 = 6.0;

/// How much of a cover may be cut off so that it fills a label, and how much when that isn't enough
/// and the title goes beside it.
pub(super) const FILLS: f32 = 0.56;
pub(super) const TRIMS: f32 = 0.84;

/// The label of a cartridge, printed to its edges. `at` is its corner. With `head`, the system's
/// name is at its top. Without `words`, nothing is written that is too small to be read.
pub(super) fn label(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    (w, h): (f32, f32),
    (system, title): (&str, &str),
    cover: Option<&Cover>,
    (head, words): (bool, bool),
) {
    let head = head && words;
    let [wash, _, icon, ink] = strip(system);
    // The paper takes the strongest color of the cover, so the two belong together.
    let (mut paper, mut icon, mut ink) = ([wash, wash], icon, ink);
    let red = short_name(system) == "Switch";
    if let Some(Cover { print, .. }) = cover
        && !red
    {
        paper = [0.66, 0.4].map(|white| print.inks[0].mix(Color::WHITE, white));
        let dark = print.inks[0].mix(Color::hex(0x10151c), 0.82);
        ink = if dark.contrast(paper[0]) >= 4.5 { dark } else { ink };
        icon = ink;
    }
    let raise = |x: f32, y: f32, by: f32| at * Mat4::translate(x, y, by);
    object.gloss = 0.7;
    let sheet = Paint::Fill(paper[0], paper[1], 0.0);
    p.plane(object, &raise(0.0, 0.0, 0.1), (w, h), true, sheet, paper[0]);
    let line = if head { 22.0 } else { 0.0 };
    let words_at = raise(0.0, 0.0, 0.3);
    if head {
        let px = 12.5;
        let side = px * 1.25;
        let name = p.fonts.fit(px, &short_name(system).to_uppercase(), w - px * 2.4 - side);
        let left = 9.0;
        let mark = Paint::Ink(sign(system).0.picture);
        let top = (line - side) / 2.0 + 0.6;
        p.plane(object, &raise(left, top, 0.3), (side, side), true, mark, icon);
        let base = top + side / 2.0 + px * 0.35;
        p.plane_text(object, &words_at, px, left + side + px * 0.36, base, ink, &name);
    }
    // Where the words go when the cover doesn't fill the label.
    let mut free = Rect::new(0.0, line, w, h - line);
    let (mut px, mut most) = (21.0, 5);
    if let Some(cover) = cover {
        let (own, room) = (cover.print.aspect, w / (h - line));
        let mut size = (w, h - line);
        if cover.print.printed {
            // It has the title on it already.
            free.w = 0.0;
        } else if own < FILLS * room {
            size.0 = size.1 * own / TRIMS;
            free = Rect::new(size.0, line, w - size.0, size.1);
        } else if room < FILLS * own {
            size.1 = w / own / TRIMS;
            free = Rect::new(0.0, line + size.1, w, h - line - size.1);
        } else {
            free.w = 0.0;
        }
        print(p, object, raise(0.0, line, 0.2), size, cover);
        (px, most) = (15.0, 4);
    }
    // A cartridge is never blank: its title is on it until the picture is there.
    if words && free.w > 40.0 && free.h > 16.0 {
        // The longest word stays whole.
        let parts = title.split_whitespace();
        let long = parts.map(|word| p.fonts.width(px, word)).fold(1.0, f32::max);
        px *= ((free.w - 16.0) / long).clamp(0.6, 1.0);
        let rows =
            p.fonts.wrap(px, title, free.w - 14.0, most.min((free.h / (1.16 * px)) as usize));
        let first = free.y + free.h / 2.0 - (rows.len() as f32 / 2.0 - 0.8) * 1.16 * px;
        for (row, text) in rows.iter().enumerate() {
            let left = free.x + (free.w - p.fonts.width(px, text)) / 2.0;
            let base = first + row as f32 * 1.16 * px;
            p.plane_text(object, &words_at, px, left, base, ink, text);
        }
    }
    object.gloss = 0.0;
}

/// The label of an app: its icon on paper in the icon's own color.
pub(super) fn sticker(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    (w, h): (f32, f32),
    cover: Option<&Cover>,
) {
    let ink = cover.map_or(Color::hex(0xb9c6d0), |cover| cover.print.inks[0]);
    let paper = [0.62, 0.34].map(|white| ink.mix(Color::WHITE, white));
    let raise = |x: f32, y: f32, by: f32| at * Mat4::translate(x, y, by);
    object.gloss = 0.7;
    let sheet = Paint::Fill(paper[0], paper[1], 0.0);
    p.plane(object, &raise(0.0, 0.0, 0.1), (w, h), true, sheet, paper[0]);
    if let Some(cover) = cover {
        let side = 0.84 * w.min(h);
        let spot = raise((w - side) / 2.0, (h - side) / 2.0, 0.2);
        print(p, object, spot, (side, side), cover);
    }
    object.gloss = 0.0;
}

/// The back of the box, printed on the back of the game. `at` is the corner of its recess.
pub(super) fn reverse(
    p: &mut Painter,
    object: &mut Object,
    at: Mat4,
    size: (f32, f32),
    system: &str,
    image: Option<&Arc<Image>>,
) {
    if let Some(image) = image {
        p.picture(REVERSE_SLOT, Some(image));
        let spot = at * Mat4::translate(0.0, 0.0, 0.2 - WELL);
        object.gloss = 0.5;
        p.plane(object, &spot, size, true, Paint::Slot(REVERSE_SLOT, 0.0), Color::WHITE);
        object.gloss = 0.0;
    } else {
        let mark = 74.0;
        let (left, top) = ((size.0 - mark) / 2.0, (size.1 - mark) / 2.0);
        let spot = at * Mat4::translate(left, top, 0.2 - WELL);
        let ink = Paint::Ink(sign(system).0.picture);
        p.plane(object, &spot, (mark, mark), true, ink, Color::BLACK.alpha(0.2));
    }
}

/// A game on a disc: clear plastic with a silver layer, a printed face and a hole.
pub(super) fn disc(
    app: &mut App,
    p: &mut Painter,
    object: &mut Object,
    index: usize,
    (at, z): (Mat4, f32),
    detail: Detail,
    make: Make,
) {
    let cell = detail.is_cell();
    // Seen this small, in a folder, silver paint is as good as metal and is drawn in one go.
    let plain = make.thin < 1.0 && !make.words;
    let cover = app.cover_of(p, index, cell);
    let radius = CART.size.0 / 2.0;
    let foil = foil(&app.games[index].system);
    let at = at * Mat4::translate(CART.origin[0], CART.origin[1], 0.0);
    let mut dot = |p: &mut Painter, share: f32, color: Color, z: f32| {
        let far = share * radius;
        let paint = Paint::Fill(color.mix(Color::WHITE, 0.4), color, far);
        let spot = at * Mat4::translate(-far, -far, z);
        p.plane(object, &spot, (2.0 * far, 2.0 * far), true, paint, Color::WHITE);
    };
    if plain {
        dot(p, 1.0, Color::hex(0xc9d0d6), 0.0);
        dot(p, 0.13, Color::hex(0x5b636c), 0.4);
    } else {
        p.disc(object, &(at * Mat4::translate(0.0, 0.0, 0.03 * radius)), radius, false, foil);
    }
    // The light on it is drawn after its print.
    let front = |by: f32| at * Mat4::translate(0.0, 0.0, 0.03 * radius + by);
    object.over = Some(z + 3.0);
    let (inner, outer) = (PRINT.0 * radius, PRINT.1 * radius);
    let size = (2.0 * outer, 2.0 * outer);
    let paint = match &cover {
        Some(Cover { key: Some(key), image, .. }) => p.art_paint(key, image.as_ref(), 1.0, outer),
        Some(Cover { image: Some(image), .. }) => {
            p.picture(p.game_slot, Some(image));
            let layer = LAYER_PICTURE + p.game_slot;
            Some(Paint::Raw { layer, uv: fill(image, 1.0), radius: outer })
        }
        _ => None,
    };
    if let Some(Paint::Raw { layer, uv, radius }) = paint {
        let paint = Paint::Ring { layer, uv, radius, hole: inner };
        let spot = front(0.15) * Mat4::translate(-outer, -outer, 0.0);
        p.plane(object, &spot, size, true, paint, Color::WHITE);
    }
    if !plain {
        p.disc(object, &front(0.3), radius, true, Color::WHITE);
    }
    object.over = None;
}
