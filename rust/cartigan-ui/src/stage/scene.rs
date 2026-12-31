//! Split from `stage.rs` so this part can be read on its own.

use super::*;

/// Everything about the pieces that the page around them follows.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    /// How visible the caption is, and how far it still has to go, in units.
    pub caption: Shown,
    /// The same for the name of what goes away, where that doesn't just make room.
    pub leaving: Option<Shown>,
    /// How much of the shadow on the ground shows.
    pub ground: f32,
    /// Progress of the insertion.
    pub insert: Option<f32>,
}

/// Adds the pieces to the upper screen.
pub fn build(app: &mut App, p: &mut Painter, u: f32, now: f64) -> Scene {
    let (left, top) = corner(p, u);
    let place = |(x, y): (f32, f32)| (x + left, y + top);
    // The slot is at the edge, and a tall half has more room before it.
    let beyond = if app.is_alone() { top.max(0.0) } else { 0.0 };
    let mut scene = Scene { caption: (1.0, 0.0, 0.0), leaving: None, ground: 1.0, insert: None };
    let road = Road::new(app, p, u);
    let since = (now - app.changed).max(0.0);
    let own = if app.other_slot { OTHER_SLOT } else { GAME_SLOT };
    p.game_slot = own;
    if since > 0.3 && !app.in_guestbook() {
        app.fetch_ahead();
    }
    if let Some(rewind) = app.rewinding(now) {
        let from = stance(app, rewind.end);
        let waits = app.piece != Piece::Game(rewind.game);
        if waits && matches!(app.piece, Piece::Game(_)) {
            p.game_slot = if app.other_slot { GAME_SLOT } else { OTHER_SLOT };
        }
        let mut scene =
            goes_in(app, p, u, (rewind.game, rewind.quick), rewind.at(now), from, scene);
        if waits {
            // The words below still are about this game.
            scene.leaving = Some(std::mem::replace(&mut scene.caption, (0.0, 0.0, 0.0)));
        }
        p.game_slot = own;
        return scene;
    }
    match (app.view, app.piece) {
        (View::Ritual { start }, Piece::Game(index)) => {
            let from = stance(app, start);
            let t = (now - start) as f32;
            return goes_in(app, p, u, (index, app.ritual_quick), t, from, scene);
        }
        (View::Paused, Piece::Game(index)) if app.seated() => {
            let out =
                app.eject.map_or(0.0, |since| phase((now - since) as f32, 0.05, EJECT as f32));
            let pressed = app.hold.map_or(0.0, |since| phase((now - since) as f32, 0.15, 0.65));
            let up = ease_out(since as f32 / 0.42);
            let fresh = if app.fresh() { 34.0 } else { 0.0 };
            let seated = beyond + mix(TRAVEL, SEATED - fresh + 9.0 * pressed, up);
            let sway = idle(app, false, now).map(|angle| angle * mix(0.22, 1.0, out));
            let at = place((GAME.0, mix(GAME.1 + seated, game_at(app, index, sway).1, out)));
            game_piece(app, p, u, index, Pose::at(at, turned(sway)));
            scene.caption.0 = up * (1.0 - out);
            scene.ground = phase(out, 0.6, 1.0);
            game_shade(app, p, u, index, at.0, sway, scene.ground);
        }
        (_, Piece::Game(index)) => {
            let turn = idle(app, false, now);
            let mut pose = Pose::at(place(game_at(app, index, turn)), turned(turn));
            match app.before {
                Some(Piece::Folder(folder)) if since < TO_GAME => {
                    trade(app, p, u, (folder, index), pose, (since / TO_GAME) as f32, now);
                    (scene.caption, scene.leaving) = traded(road, since as f32);
                    return scene;
                }
                Some(Piece::Game(old)) if now < app.belt.end() => {
                    let (at, was) = belt(app, now);
                    if old < app.games.len() {
                        p.game_slot = if app.other_slot { GAME_SLOT } else { OTHER_SLOT };
                        let left = app.spin.left;
                        let old_pose = Pose::at(place(game_at(app, old, left)), turned(left));
                        let old_pose = road.along(old_pose, was);
                        game_piece(app, p, u, old, old_pose);
                        game_shade(app, p, u, old, old_pose.x, left, old_pose.opacity);
                        p.game_slot = own;
                    }
                    pose = road.along(pose, at);
                    scene.caption = road.title(at);
                    scene.leaving = road.melts.then(|| road.title(was));
                }
                None | Some(Piece::Avatar | Piece::Record(_)) if since < 0.42 => {
                    // It is put down on the shelf.
                    let t = ease_out(since as f32 / 0.42);
                    pose.y -= 46.0 * (1.0 - t);
                    pose.opacity = t;
                    scene.caption.0 = t;
                }
                _ => {}
            }
            game_piece(app, p, u, index, pose);
            game_shade(app, p, u, index, pose.x, turn, pose.opacity);
        }
        (_, Piece::Folder(index)) => {
            let turn = idle(app, true, now);
            let mut pose = Pose::at(place(folder_at(turn)), turned(turn));
            let tint = app.folder_color(index);
            let mut open = Open::default();
            match app.before {
                Some(Piece::Game(game)) if since < TO_BOX => {
                    let mut game_pose = pose;
                    (game_pose.x, game_pose.y) = place(game_at(app, game, app.spin.left));
                    trade(app, p, u, (index, game), game_pose, 1.0 - (since / TO_BOX) as f32, now);
                    (scene.caption, scene.leaving) = traded(road, since as f32);
                    return scene;
                }
                Some(Piece::Folder(old)) if now < app.belt.end() => {
                    let (at, was) = belt(app, now);
                    if old < app.filters.len() {
                        let color = app.folder_color(old);
                        let left = app.spin.left;
                        let old_pose = Pose::at(place(folder_at(left)), turned(left));
                        let old_pose = road.along(old_pose, was);
                        let camera = camera(p, u);
                        let open = ajar(swept(was), app.lids[1].at(now));
                        folder_piece(app, p, camera, old, old_pose, color, open, true);
                        folder_shade(p, u, old_pose.x, left, old_pose.opacity);
                    }
                    pose = road.along(pose, at);
                    open = swept(at);
                    scene.caption = road.title(at);
                    scene.leaving = road.melts.then(|| road.title(was));
                }
                None | Some(Piece::Avatar | Piece::Record(_)) if since < 0.42 => {
                    let t = ease_out(since as f32 / 0.42);
                    pose.y -= 40.0 * (1.0 - t);
                    pose.opacity = t;
                    scene.caption.0 = t;
                }
                _ => open = rocks(app, now - rests(app)),
            }
            let open = ajar(open, app.lids[0].at(now));
            folder_piece(app, p, camera(p, u), index, pose, tint, open, false);
            folder_shade(p, u, pose.x, turn, pose.opacity);
            // While two of them pass by, any part of the ground can show one.
            let passing = matches!(app.before, Some(Piece::Folder(_))) && now < app.belt.end();
            mirrored(app, p, u, (!passing).then_some(pose.x), pose.opacity);
        }
        (_, Piece::Avatar | Piece::Record(_)) => {
            let still = app.prefs.reduced_motion;
            // What was there before leaves first, but it doesn't have to be gone.
            let out = since as f32 / 0.3;
            let leaves = !still && out < 1.0 && !matches!(app.before, None | Some(Piece::Nothing));
            let came = if still { 1.0 } else { ease_out((since as f32 - 0.12).max(0.0) / 0.5) };
            if leaves {
                goes(app, p, u, out, scene.ground, now);
                scene.leaving = Some((1.0 - phase(out, 0.0, 0.55), 0.0, 0.0));
            }
            if let Piece::Record(track) = app.piece {
                sheets::record(app, p, u, (left, top), track, (came, 0.0), now);
                shade(p, u, (left + GAME.0, 0.0), (0.0, 0.0), (230.0, 20.0, 6.0), came);
            } else if let Some(pick) = app.visible_guest() {
                crate::guestbook::pair(app, p, pick, (left, top), u, came, now);
            } else {
                if app.panel == Panel::Passport {
                    maker::stage(app, p, came, now);
                    scene.caption.0 = came;
                    return scene;
                }
                let camera = camera(p, u);
                profile::character(app, p, camera, (left, top), came, now);
            }
            scene.caption.0 = came;
        }
        _ => {
            scene.caption.0 = 0.0;
            scene.ground = 0.0;
        }
    }
    scene
}

/// A game that is `t` seconds on its way into the device, with its machine or without one. `from` is
/// how it stood before.
pub(super) fn goes_in(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    (index, quick): (usize, bool),
    t: f32,
    from: [f32; 3],
    mut scene: Scene,
) -> Scene {
    let (left, top) = corner(p, u);
    let place = |(x, y): (f32, f32)| (x + left, y + top);
    // The slot is at the edge, and a tall half has more room before it.
    let beyond = if app.is_alone() { top.max(0.0) } else { 0.0 };
    // Beyond the edge at the hinge.
    let far = if app.upside_down() { -(TRAVEL + beyond) } else { TRAVEL + beyond };
    if !quick {
        let t = t.clamp(0.0, LONG);
        let machine = machines::machine(&app.games[index].system);
        let rest = place(game_at(app, index, from));
        loading::draw(app, p, u, index, machine, (rest, from), far, t);
        scene.ground = 1.0 - phase(t, 0.0, 0.2);
        game_shade(app, p, u, index, rest.0, from, scene.ground);
        scene.caption.0 = 1.0 - phase(t, 0.0, 0.26);
        // The hinge takes the machine with the game in it.
        scene.insert = Some(slot_time(t));
        return scene;
    }
    let t = (t / RITUAL_FULL).clamp(0.0, 1.0);
    let from_y = game_at(app, index, from).1;
    let facing = ease_out(t / 0.41);
    let [y] = track(
        t,
        &[
            (0.31, [0.0], Ease::Both),
            (0.83, [0.92], Ease::Out),
            (0.89, [0.93], Ease::In),
            (0.97, [1.0], Ease::Out),
        ],
    );
    let way = if app.upside_down() { -(GAME.1 + 130.0) - beyond } else { TRAVEL + beyond };
    let at = place((GAME.0, mix(from_y, GAME.1 + way, y)));
    let turn = from.map(|angle| angle * (1.0 - facing));
    game_piece(app, p, u, index, Pose::at(at, turned(turn)));
    // The shelf makes room for it.
    scene.ground = 1.0 - phase(t, 0.04, 0.3);
    game_shade(app, p, u, index, at.0, turn, scene.ground);
    scene.caption.0 = 1.0 - phase(t, 0.0, 0.26);
    scene.insert = Some(t);
    scene
}

/// What stood here makes room for something else.
pub(super) fn goes(app: &mut App, p: &mut Painter, u: f32, t: f32, ground: f32, now: f64) {
    let (left, top) = corner(p, u);
    let (turn, seen) = (app.spin.left, ground * (1.0 - t));
    let leave = |(x, y): (f32, f32)| {
        let mut pose = Pose::at((x + left, y + top - 34.0 * t * t), turned(turn));
        (pose.opacity, pose.scale) = (seen, 1.0 - 0.1 * t);
        pose
    };
    match app.before {
        Some(Piece::Folder(index)) if index < app.filters.len() => {
            let (pose, tint) = (leave(folder_at(turn)), app.folder_color(index));
            folder_piece(app, p, camera(p, u), index, pose, tint, Open::default(), true);
            folder_shade(p, u, pose.x, turn, seen);
        }
        Some(Piece::Game(index)) if index < app.games.len() => {
            let pose = leave(game_at(app, index, turn));
            game_piece(app, p, u, index, pose);
            game_shade(app, p, u, index, pose.x, turn, seen);
        }
        Some(Piece::Record(song)) => {
            sheets::record(app, p, u, (left, top), song, (1.0, t), now);
            shade(p, u, (left + GAME.0, 0.0), (0.0, 0.0), (230.0, 20.0, 6.0), 1.0 - t);
        }
        _ => {}
    }
}

/// When a game leaves its folder, as a share of the way.
pub(super) const OUT: f32 = 0.3;

/// The box hands over a game: 0 is the closed box and 1 the game alone.
pub(super) fn trade(
    app: &mut App,
    p: &mut Painter,
    u: f32,
    (folder, game): (usize, usize),
    rest: Pose,
    t: f32,
    now: f64,
) {
    let em = 21.4;
    let [y, z, scale, opacity] = track(
        t,
        &[
            (0.0, [0.0, 0.0, 1.0, 1.0], Ease::In),
            (0.46, [11.9, -1.6 * em, 0.94, 1.0], Ease::Both),
            (0.84, [49.6, -5.0 * em, 0.68, 0.0], Ease::Out),
        ],
    );
    let (left_edge, top) = corner(p, u);
    // One of the two is only now on its way in, and the other one turns from how it stood.
    let left = app.spin.left;
    let own = if app.piece == Piece::Game(game) { left } else { idle(app, true, now) };
    let middle = folder_at(own).1;
    let level = ease_out(t / 0.4);
    let away = [-8.0, -9.0, -3.0];
    let turn = std::array::from_fn(|i| mix(own[i], away[i], level));
    let mut pose = Pose::at((BOX.0 + left_edge, middle + top + y), turned(turn));
    (pose.z, pose.scale, pose.opacity) = (z, scale, opacity);
    let apart = phase(t, 0.0, 0.5);
    let wing = |side: f32| [side * 20.0 * apart, -21.0 * apart, side * 9.0 * apart];
    let lift = -21.0 * phase(t, 0.0, OUT);
    let same = app.folder_carts(folder).first() == Some(&Cart::Game(game));
    let open = Open {
        pocket: WIDE_OPEN * flung(phase(t, 0.0, 0.4)),
        inserts: [wing(-1.0), wing(1.0), [0.0, lift, 0.0]],
        // The same game goes on from where it stood. Another one takes its place there.
        taken: if same { f32::from(u8::from(t >= OUT)) } else { phase(t, 0.22, OUT + 0.06) },
        // It gives way a little under the lid.
        squash: 0.05 * ((t / OUT).min(1.0) * std::f32::consts::PI).sin(),
    };
    // It can still be swinging from before.
    let rocks = rocks(app, now - app.rested);
    let mut swings =
        Open { pocket: open.pocket + rocks.pocket, squash: open.squash + rocks.squash, ..open };
    for (insert, own) in swings.inserts.iter_mut().zip(rocks.inserts) {
        insert[1] += own[1];
    }
    let tint = app.folder_color(folder);
    folder_piece(app, p, camera(p, u), folder, pose, tint, swings, false);
    let [y, z, scale] = track(
        t,
        &[
            (OUT, [-33.2, 2.0 * em, 0.64], Ease::Both),
            (0.47, [-26.0, 3.0 * em, 0.72], Ease::Both),
            (0.81, [-4.7, 0.5 * em, 1.015], Ease::Out),
            (1.0, [0.0, 0.0, 1.0], Ease::Out),
        ],
    );
    folder_shade(p, u, pose.x, turn, 1.0 - phase(t, 0.0, 0.4));
    mirrored(app, p, u, Some(pose.x), 1.0 - phase(t, 0.0, 0.4));
    let own = if app.piece == Piece::Game(game) { idle(app, false, now) } else { app.spin.left };
    let level = phase(t, OUT, 0.95);
    let turn = std::array::from_fn(|i| mix(turn[i], own[i], level));
    // It leaves the folder from exactly where it is in it.
    let (shape, _) = Cart::Game(game).outline(app);
    let [x, down, deep] = FIRST;
    let stood = Pose { squash: swings.squash, ..pose }.matrix(&FOLIO).point([
        x,
        down + swings.inserts[2][1] + rises(&shape, down, INSIDE, 0.0),
        deep,
    ]);
    let free = phase(t, OUT, 0.58);
    let goal = [rest.x, rest.y + y, z];
    let [x, y, z] = std::array::from_fn(|i| mix(stood[i], goal[i], free));
    let scale = mix(INSIDE * pose.scale, scale, free);
    let pose = Pose { z, scale, opacity: open.taken, ..Pose::at((x, y), turned(turn)) };
    game_piece(app, p, u, game, pose);
    game_shade(app, p, u, game, pose.x, turn, phase(t, 0.7, 1.0));
}

/// Darkens the shelf right under a piece at `x`, and so far behind the middle or before it, that is turned by `yaw` degrees. `lift` is how far it
/// is off the shelf, from 0 to 1.
pub fn shade(
    p: &mut Painter,
    u: f32,
    (x, z): (f32, f32),
    (yaw, lift): (f32, f32),
    size: (f32, f32, f32),
    strength: f32,
) {
    let top = corner(p, u).1;
    p.contact(camera(p, u), [x, SHELF + top, z], (yaw.to_radians(), lift), size, strength);
}

/// The shadow of a tipped piece is softer, because less of it touches the shelf.
pub(super) fn game_shade(
    app: &App,
    p: &mut Painter,
    u: f32,
    index: usize,
    x: f32,
    turn: [f32; 3],
    strength: f32,
) {
    let kind = die(&app.games[index].system);
    let [.., right, left] = Shell::of(kind).corners;
    let round = if kind.is_disc() { 6.0 } else { right.abs().min(left.abs()) };
    let size = game_foot(app, index).1;
    let lift = turn[0].to_radians().sin().abs();
    shade(p, u, (x, 0.0), (turn[1], lift), (size.0.max(30.0), size.1, round), strength);
}

/// The ground under the large folder shows it upside down where that is water, and the folder mirrors
/// the wallpaper. `x` is where it stands, if only one does.
pub(super) fn mirrored(app: &App, p: &mut Painter, u: f32, x: Option<f32>, much: f32) {
    if app.eases.lite {
        return;
    }
    let water = app.prefs.wallpaper == Wallpaper::Waves;
    let mirror = if water { 0.45 * much } else { 0.0 };
    let floor = SHELF + corner(p, u).1;
    let span = x.map_or([0.0, p.size.0 / u], |x| [x - BESIDE, x + BESIDE]);
    p.ground = Some(Ground { floor, scale: u, mirror, shade: [0.0, 0.0, 1.0], span });
}

pub(super) fn folder_shade(p: &mut Painter, u: f32, x: f32, turn: [f32; 3], strength: f32) {
    let lift = turn[0].to_radians().sin().abs();
    shade(p, u, (x, 0.0), (turn[1], lift.max(0.35)), (262.0, 48.0, 40.0), 0.62 * strength);
}

/// Where the light of the slot is while a machine takes the game, `t` seconds after the press.
pub(crate) fn slot_time(t: f32) -> f32 {
    1.0 - 0.8 * ((LONG - t) / 0.72).min(1.25)
}

/// The slot at the hinge lights up while a game goes in. Drawn along one edge of each screen.
pub fn slot(p: &mut Painter, u: f32, t: f32, bottom: bool) {
    let (w, h) = p.size;
    let edge = if bottom { h } else { 0.0 };
    let width = 239.0 * u;
    let [strength, wide, tall] = track(
        t,
        &[
            (0.46, [0.0, 0.4, 0.12], Ease::Out),
            (0.69, [0.57, 1.0, 0.52], Ease::Both),
            (0.88, [0.35, 1.0, 0.48], Ease::In),
            (0.955, [1.0, 1.14, 1.0], Ease::Out),
            (1.0, [0.56, 1.18, 0.64], Ease::Out),
        ],
    );
    let (rw, rh) = (width * wide, 44.0 * u * tall);
    let glow = crate::geometry::Rect::new((w - rw) / 2.0, edge - rh / 2.0, rw, rh);
    p.soft(glow, rh / 2.0, 26.0 * u * tall.max(0.2), Color::hex(0x7ff5e2).alpha(0.75 * strength));
    let [grow, shown] = track(
        t,
        &[
            (0.18, [0.25, 0.0], Ease::Out),
            (0.42, [1.0, 1.0], Ease::Out),
            (1.0, [1.0, 1.0], Ease::Out),
        ],
    );
    let lip = crate::geometry::Rect::new(
        (w - width * grow) / 2.0,
        edge - 5.0 * u,
        width * grow,
        10.0 * u,
    );
    p.fill(lip, 4.0 * u, Color::hex(0x12232c).alpha(0.92 * shown));
    let line = if bottom { lip.y } else { lip.y + lip.h - 1.4 * u };
    let beam = crate::geometry::Rect::new(lip.x + 5.0 * u, line, lip.w - 10.0 * u, 1.4 * u);
    p.fill(beam, 0.7 * u, Color::hex(0xbdfff4).alpha(shown * mix(0.35, 1.0, strength)));
}

impl App {
    /// How worn a game is, from 0 to 1.
    pub(super) fn wear_of(&self, index: usize) -> f32 {
        if !self.prefs.wear {
            return 0.0;
        }
        let id = &self.games[index].id;
        let own = self.prefs.play_seconds.get(id).copied().unwrap_or(0);
        let hours = own as f32 / 3600.0;
        (hours / 60.0).min(1.0).sqrt()
    }

    /// The color of what the upper screen shows. It changes slowly, like the light in a room.
    pub(crate) fn mood(&mut self, now: f64) -> Color {
        let goal = match self.piece {
            Piece::Game(index) if index < self.games.len() => {
                self.front_art(index).map(|image| image.inks[0])
            }
            _ => None,
        };
        let goal = goal.unwrap_or_else(|| self.shade(now));
        let (since, color) = self.mood;
        let step = 1.0 - (-(now - since).max(0.0) * 5.0).exp() as f32;
        let own = if since == 0.0 { goal } else { color.mix(goal, step) };
        self.mood = (now, own);
        own
    }

    pub(super) fn front_art(&mut self, index: usize) -> Option<Arc<Image>> {
        let game = &self.games[index];
        if self.prints_round(index) || game.media_image.is_some() {
            self.label_art(index, true)
        } else {
            self.cover(index, true)
        }
    }

    /// The picture on a game. The small one stands in until the large one is there.
    pub(super) fn game_art(&mut self, index: usize, small: bool) -> Option<Arc<Image>> {
        let large = if small { None } else { self.front_art(index) };
        large.or_else(|| self.small_art(index))
    }

    /// The picture on a game in the current slot. If the large one has to wait for a frame with time
    /// to send it, the small one from the atlas stands in, not nothing.
    pub(super) fn cover_of(&mut self, p: &mut Painter, index: usize, cell: bool) -> Option<Cover> {
        let art = self.game_art(index, cell);
        let waits = !cell && art.as_ref().is_some_and(|image| !p.takes(p.game_slot, image));
        let art = if waits { self.small_art(index) } else { art };
        Cover::of(p, art, self.small_key(index), cell || waits)
    }

    pub(crate) fn small_key(&self, index: usize) -> String {
        let game = &self.games[index];
        let own = self.prints_round(index)
            || (game.media_image.is_some() && self.cover_uri(index).is_none());
        format!("small:{}{}", if own { "label:" } else { "" }, game.id)
    }

    pub(crate) fn small_art(&mut self, index: usize) -> Option<Arc<Image>> {
        let game = &self.games[index];
        if self.prints_round(index) || game.media_image.is_some() {
            self.label_art(index, false)
        } else {
            self.cover(index, false)
        }
    }

    /// Gets the pictures that the next press may need, so no game shows up blank.
    pub(super) fn fetch_ahead(&mut self) {
        let near = match self.view {
            View::Tab(Tab::Home) => [Some(self.selected), None],
            View::Tab(Tab::Collection) => [self.selected.checked_sub(1), Some(self.selected + 1)],
            _ => return,
        };
        for place in near.into_iter().flatten() {
            if let Some(index) = self.shown.get(place) {
                self.front_art(*index);
            }
        }
    }

    /// Up to three games or apps in a folder.
    pub(crate) fn folder_carts(&self, index: usize) -> Vec<Cart> {
        if index == quick::LAST {
            return self.quick_game().map(Cart::Game).into_iter().collect();
        }
        let apps = matches!(self.filters.get(index), Some(Filter::Media | Filter::Android));
        let cart = if apps { Cart::App } else { Cart::Game };
        let folder = self.closed.get(index);
        folder.map_or(Vec::new(), |folder| folder.inside.iter().copied().map(cart).collect())
    }
}
