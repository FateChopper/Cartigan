//! Split from `stage.rs` so this part can be read on its own.

use super::*;

/// How the folder deviates from its resting state.
#[derive(Clone, Copy, Default)]
pub(super) struct Open {
    /// Degrees that the front leans out.
    pub(super) pocket: f32,
    /// Shift in units and turn in degrees of the left, right and middle game.
    pub(super) inserts: [[f32; 3]; 3],
    /// The middle game left the folder.
    pub(super) taken: f32,
    /// As for a [`Pose`].
    pub(super) squash: f32,
}

/// Size of the front of the folder, and how far it leans at rest, in degrees.
pub(crate) const POCKET: (f32, f32) = (300.0, 116.0);
pub(super) const LEANS: f32 = 13.0;
/// How far it leans out beyond that when the folder is open.
pub(super) const WIDE_OPEN: f32 = 48.0;
/// No part of it is further from its middle, however it is turned and whatever leaves it.
pub(super) const BESIDE: f32 = 250.0;
/// Room for a game in the folder, and how large it is there.
pub(super) const CARD: (f32, f32) = (116.0, 154.0);
pub(super) const INSIDE: f32 = 0.66;

/// Where the middle game stands in the folder.
pub(super) const FIRST: [f32; 3] = [146.3, 66.0, 7.0];

/// How far a game is moved in the folder, from where the middle of its place is `down`. A low one
/// stands higher, so that the front of the folder never leaves a gap below it.
pub(super) fn rises(shape: &Rect, down: f32, size: f32, out: f32) -> f32 {
    let edge = -CARD.1 / 2.0 + size * shape.h - out;
    edge.max(FOLIO.size.1 - POCKET.1 + 18.0 - down) - size * (shape.y + shape.h)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn folder_piece(
    app: &mut App,
    p: &mut Painter,
    camera: Camera,
    index: usize,
    pose: Pose,
    tint: Color,
    open: Open,
    small: bool,
) {
    let last = index == quick::LAST;
    // A folder that leaves can be gone from the list already.
    if pose.opacity <= 0.003 || index >= app.filters.len() && !last {
        return;
    }
    // One that leaves and those on the lower screen make do with small pictures, because there are few large ones.
    let covers = app.folder_carts(index);
    // The middle game is the first one, and a pair uses the middle and the right.
    let order =
        if covers.len() > 2 { [Some(1), Some(2), Some(0)] } else { [None, Some(1), Some(0)] };
    let at = Pose { squash: pose.squash + open.squash, ..pose }.matrix(&FOLIO);
    let (w, h) = FOLIO.size;
    let mut object = p.object(camera);
    object.opacity = pose.opacity;
    let coat = p.coat;
    let tint = coat.tint(tint);
    let mut inside = Inside {
        open: (open.pocket / WIDE_OPEN).clamp(0.0, 1.0),
        turns: [0.0, 0.0, 0.0, 1.0 - open.taken],
        // The one with the last game goes on, like Playing.
        finish: app.filters.get(index).map_or(Finish::Arrows, front_of),
        ..Inside::default()
    };
    // The games, as the cartridges and discs that they are.
    let slot = p.game_slot;
    for (insert, place) in order.into_iter().enumerate() {
        let Some(cart) = place.and_then(|place| covers.get(place)).copied() else { continue };
        let [x, y, turn] = open.inserts[insert];
        let (middle, down, deep, tilt) = [
            (76.0, 80.0, -15.0, -10.0),
            (216.5, 80.0, -4.0, 10.0),
            (FIRST[0], FIRST[1], FIRST[2], 0.0),
        ][insert];
        let (shape, _) = cart.outline(app);
        // The last game is alone in its folder, so it is larger and looks out further. A high one
        // still ends behind the front.
        let (size, out) = match last {
            true if shape.h > 1.2 * shape.w => (1.32 * INSIDE, 26.0),
            true => (1.5 * INSIDE, 26.0),
            false => (INSIDE, 0.0),
        };
        let rise = rises(&shape, down, size, out);
        let own = at
            * Mat4::translate(middle + x, down + y, deep)
            * Mat4::rotate_z((tilt + turn).to_radians())
            * Mat4::translate(0.0, rise, 0.0)
            * Mat4::scale(size)
            * Mat4::translate(-CART.origin[0], -CART.origin[1], 0.0);
        // Its shade on what is behind it.
        let lean = (tilt + turn).to_radians();
        let (sin, cos) = lean.sin_cos();
        let (x0, y0) = (size * shape.center().0, rise + size * shape.center().1);
        let disc = if cart.die(app).is_disc() { -1.0 } else { 1.0 };
        inside.turns[insert] = lean;
        inside.games[insert] = [
            middle + x + cos * x0 - sin * y0 - w / 2.0,
            down + y + sin * x0 + cos * y0 - h / 2.0,
            disc * size * shape.w / 2.0,
            size * shape.h / 2.0,
        ];
        if insert == 2 {
            object.opacity = pose.opacity * (1.0 - open.taken);
            object.late = open.taken > 0.0;
        }
        // Each one has a place of its own for a large picture.
        p.game_slot = insert;
        let detail = if small { Detail::Small } else { Detail::Front };
        let make = Make { thin: 0.5, words: !small };
        put_cart(app, p, &mut object, cart, (own, deep + pose.z), detail, make);
    }
    p.game_slot = slot;
    object.opacity = pose.opacity;
    object.late = false;
    if coat.is_classic() {
        let whole = at * Mat4::translate(w / 2.0, h / 2.0, 0.0);
        p.fold(&mut object, &whole, Fold::Tray, tint.mix(Color::BLACK, 0.07), inside);
    } else {
        crate::outfit::folder_back(p, &mut object, &at, (w, h), tint);
    }
    // The front leans out from its lower edge.
    let leans = (LEANS + open.pocket).to_radians();
    let front = at
        * Mat4::translate((w - POCKET.0) / 2.0, h, 14.0)
        * Mat4::rotate_x(-leans)
        * Mat4::translate(0.0, -POCKET.1, 0.0);
    let sign = if last { quick::sign() } else { home::emblem(&app.filters[index]).0 };
    // Like in R370, all games wear Cartigan's own mark.
    let sign = if *sign == POCKET_ALL { &BRAND } else { sign };
    let mark = 62.0;
    let spot = |down: f32, up: f32| {
        // Its lower edge would look out below the front when that lies almost flat.
        let up_front = 1.5 + 9.0 * inside.open;
        front
            * Mat4::translate(
                (POCKET.0 - mark) / 2.0,
                (POCKET.1 - mark) / 2.0 - up_front + down,
                up,
            )
    };
    let picture = sign.picture;
    if !coat.is_classic() {
        let ink = crate::outfit::folder_front(p, &mut object, &front, POCKET, tint);
        p.plane(&mut object, &spot(0.0, 5.0), (mark, mark), true, Paint::Ink(picture), ink);
        return p.finish(object);
    }
    // Less light gets between it and the games.
    let deep = Color::BLACK.alpha(0.28 * (1.0 - inside.open));
    let lip = h - POCKET.1 * leans.cos();
    let gap = at * Mat4::translate(26.0, lip + 14.0, 13.5) * Mat4::rotate_z(-90.0_f32.to_radians());
    let fades = Paint::Fill(deep, deep.alpha(0.0), 0.0);
    p.plane(&mut object, &gap, (26.0, w - 52.0), true, fades, Color::WHITE);
    let middle = front * Mat4::translate(POCKET.0 / 2.0, POCKET.1 / 2.0, 0.0);
    p.fold(&mut object, &middle, Fold::Front, tint, inside);
    let dark = tint.mix(Color::BLACK, 0.62).alpha(0.42);
    p.plane(&mut object, &spot(3.6, 7.2), (mark, mark), true, Paint::Shade(picture), dark);
    // It stands out of the front, so its sides show when the folder turns.
    let side = tint.mix(Color::WHITE, 0.62);
    let layers: &[f32] = if small { &[7.8] } else { &[7.6, 8.2, 8.8, 9.4] };
    for up in layers {
        p.plane(&mut object, &spot(0.0, *up), (mark, mark), true, Paint::Ink(picture), side);
    }
    object.gloss = 0.9;
    let top = Paint::Raised(picture, mark);
    p.plane(
        &mut object,
        &spot(0.0, if small { 9.0 } else { 10.0 }),
        (mark, mark),
        true,
        top,
        Color::WHITE,
    );
    object.gloss = 0.0;
    p.finish(object);
}

/// What is on the front of a folder, beside its sign.
pub(super) fn front_of(filter: &Filter) -> Finish {
    match filter {
        Filter::All => Finish::Toys,
        Filter::Favorites => Finish::Hearts,
        Filter::Media => Finish::Tunes,
        Filter::Android => Finish::Apps,
        Filter::Shelf(_) => Finish::Cloth,
        Filter::Recent => Finish::Waves,
        Filter::Progress(Progress::Playing) => Finish::Arrows,
        Filter::Progress(Progress::Finished) => Finish::Party,
        Filter::Progress(Progress::Someday) => Finish::Night,
        Filter::System(_) | Filter::Search => Finish::Dots,
    }
}

/// A folder on the lower screen, `width` pixels wide. `lift` is how much it is the chosen one: its
/// games look out and its front leans open.
pub fn small_folder(
    app: &mut App,
    p: &mut Painter,
    index: usize,
    (x, y): (f32, f32),
    width: f32,
    lift: f32,
    opacity: f32,
    now: f64,
) {
    let (camera, pose, pocket) = small_pose(app, (x, y), width, lift, now);
    let open = Open {
        pocket,
        inserts: [
            [-5.0 * lift, 14.0 - 30.0 * lift, -3.0 * lift],
            [5.0 * lift, 14.0 - 30.0 * lift, 3.0 * lift],
            [0.0, 14.0 - 34.0 * lift, 0.0],
        ],
        ..Open::default()
    };
    let tint = app.folder_color(index);
    let pose = Pose { opacity, ..pose };
    folder_piece(app, p, camera, index, pose, tint, open, true);
}

/// How a folder on the lower screen stands, and how far its front leans open.
pub(super) fn small_pose(
    app: &App,
    (x, y): (f32, f32),
    width: f32,
    lift: f32,
    now: f64,
) -> (Camera, Pose, f32) {
    let scale = width / FOLIO.size.0;
    let at = (x / scale, y / scale);
    let camera = Camera { x: at.0, y: at.1, distance: 945.6, scale };
    let calm = app.prefs.reduced_motion || app.prefs.motion == Motion::Still;
    let sway = if calm { 0.0 } else { lift * (swing(now, 4.8) - 0.5) };
    // All look the same way at rest, a little from above.
    let turn = turned([-7.0 - 3.0 * lift, -13.0 + 7.0 * lift + 9.0 * sway, 0.0]);
    // It takes a little breath on the way to being chosen, and back.
    let squash = if calm { 0.0 } else { -0.05 * (std::f32::consts::PI * lift).sin() };
    (camera, Pose { squash, ..Pose::at(at, turn) }, 9.0 * lift)
}

/// A line around a folder on the lower screen, in its own shape and turned like it. It lies behind
/// everything of the folder. `lines` are how far each one goes out, in pixels, and its color. The
/// widest comes first.
pub fn folder_line(
    app: &App,
    p: &mut Painter,
    middle: (f32, f32),
    width: f32,
    lift: f32,
    lines: &[(f32, Color)],
    now: f64,
) {
    let (camera, pose, pocket) = small_pose(app, middle, width, lift, now);
    let at = pose.matrix(&FOLIO) * Mat4::translate(0.0, 0.0, -48.0);
    let (w, h) = FOLIO.size;
    let front = at
        * Mat4::translate((w - POCKET.0) / 2.0, h, 14.0)
        * Mat4::rotate_x(-(LEANS + pocket).to_radians())
        * Mat4::translate(0.0, -POCKET.1, 0.0);
    let paper = p.is_paper();
    let classic = p.coat.is_classic();
    let bend = if paper { 0.34 } else { p.coat.bend() };
    // Its tab, its back and its front. Folders of the other themes are made of sheets.
    let case = [
        (at * Mat4::translate(-2.0, -7.5, 0.0), (128.0, 100.0), 33.0),
        (at * Mat4::translate(-2.0, 13.5, 0.0), (w + 4.0, h - 13.0), 36.0),
        (front * Mat4::translate(-3.0, -2.0, 0.0), (POCKET.0 + 6.0, POCKET.1 + 2.0), 40.0),
    ];
    let sheets = [
        (at * Mat4::translate(14.0, -5.0, 0.0), (118.0, 60.0), 17.0),
        (at * Mat4::translate(0.0, 14.0, 0.0), (w, h - 14.0), 30.0),
        (front, POCKET, 34.0),
    ];
    let parts = if classic { case } else { sheets };
    // Only these folders have a tab.
    let parts = if paper || classic { &parts[..] } else { &parts[1..] };
    for (out, color) in lines {
        let out = out / camera.scale;
        let mut object = p.object(camera);
        for (at, (w, h), round) in parts.iter().copied() {
            let round = round * bend;
            let paint = Paint::Fill(*color, *color, round + out * bend.min(1.0));
            let size = (w + 2.0 * out, h + 2.0 * out);
            let corner = at * Mat4::translate(-out, -out, 0.0);
            p.plane(&mut object, &corner, size, false, paint, Color::WHITE);
        }
        p.finish(object);
    }
}

/// How far the piece that comes and the one that leaves are from the middle.
pub(super) fn belt(app: &App, now: f64) -> (f32, f32) {
    let at = app.belt.target() - app.belt.at(now);
    (at, at - if app.forward { 1.0 } else { -1.0 })
}

/// The name of what comes when a folder and a game trade places, and of what goes.
pub(super) fn traded(road: Road, since: f32) -> (Shown, Option<Shown>) {
    let comes = |t: f32| (t, 0.0, 9.6 * (1.0 - t));
    if !road.melts {
        return (comes(phase(since, 0.0, 0.25)), None);
    }
    (comes(phase(since, 0.1, 0.32)), Some((1.0 - phase(since, 0.0, 0.14), 0.0, 0.0)))
}

/// When the large folder comes to rest after whatever stood there before.
pub(crate) fn rests(app: &App) -> f64 {
    match app.before {
        Some(Piece::Folder(_)) => app.belt.end(),
        Some(Piece::Game(_)) => app.changed + TO_BOX,
        _ => app.changed + 0.42,
    }
}

/// The front of a folder that just closed or came to rest swings on its hinge, and its games hop,
/// `since` seconds later. All of it begins and ends at rest.
pub(super) fn rocks(app: &App, since: f64) -> Open {
    let mut open = Open::default();
    let since = since as f32;
    if since <= 0.0 || since > 0.9 || app.prefs.reduced_motion || app.prefs.motion == Motion::Still
    {
        return open;
    }
    let rest = 1.0 - phase(since, 0.6, 0.9);
    let hop = |late: f32, turns: f32| {
        let t = (since - late).max(0.0);
        rest * (-6.5 * t).exp() * (turns * t).sin().abs()
    };
    open.pocket = 11.0 * hop(0.0, 12.0);
    // It is soft, so it gives way and comes back.
    open.squash = 0.05 * rest * (-5.5 * since).exp() * (13.0 * since).sin();
    for (insert, late) in open.inserts.iter_mut().zip([0.02, 0.05, 0.0]) {
        insert[1] = -7.0 * hop(late, 14.0);
    }
    open
}

/// The games in a folder lag behind while it moves, and its front swings out a little.
pub(super) fn swept(at: f32) -> Open {
    let much = at.abs().min(1.0);
    let mut open =
        Open { pocket: 14.0 * (much * std::f32::consts::PI).sin().max(0.0), ..Open::default() };
    for (insert, much) in open.inserts.iter_mut().zip([9.0, 5.0, 12.0]) {
        *insert = [much * at, -0.4 * much * at.abs(), 0.6 * much * at];
    }
    open
}

/// The same folder, but it stands open so far, from 0 to 1, and what is in it looks out.
pub(super) fn ajar(mut open: Open, much: f32) -> Open {
    open.pocket += 27.0 * much;
    for (insert, [x, y, turn]) in
        open.inserts.iter_mut().zip([[-8.0, -12.0, -5.0], [8.0, -12.0, 5.0], [0.0, -19.0, 0.0]])
    {
        *insert = [insert[0] + x * much, insert[1] + y * much, insert[2] + turn * much];
    }
    open
}

/// A little further than it should, and back.
pub(super) fn flung(t: f32) -> f32 {
    t + 0.5 * t * t * (1.0 - t)
}
