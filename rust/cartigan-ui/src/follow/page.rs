//! What stands around a map, or in its place: the team, the numbers, and what was collected.

use cartigan_core::live::{Gauge, Goal, Mate, Page, Shape};

use crate::app::App;
use crate::geometry::Rect;
use crate::paint::{Align, Painter};
use crate::theme::{Color, HEART, Theme};
use crate::tween::mix;

use super::{Follow, HURT, Look};

/// This many numbers alone leave the floating game where it is, and go below it.
const FEW: usize = 3;
/// How much of its width a map keeps beside a team.
pub(super) const MAP_PART: f32 = 0.56;
/// Seconds that a number that changed stays in the light.
const FRESH: f64 = 0.7;
/// Hearts in one line.
const HEARTS: u32 = 10;

/// Whether a page is only a few numbers.
pub(super) fn is_small(page: &Page) -> bool {
    page.chart.is_none()
        && page.team.is_empty()
        && page.goals.is_empty()
        && page.gauges.len() <= FEW
}

/// The first number, if it is one that hurts to lose.
pub(super) fn health(page: &Page) -> Option<u32> {
    let first = page.gauges.first()?;
    matches!(first.shape, Shape::Hearts(_) | Shape::Bar).then_some(first.now)
}

/// Remembers which numbers changed just now.
pub(super) fn note(changed: &mut Vec<f64>, last: Option<&Look>, look: &Look, now: f64) {
    let (Some(Look::Page(last)), Look::Page(page)) = (last, look) else {
        changed.clear();
        return;
    };
    let same = last.gauges.len() == page.gauges.len()
        && last.gauges.iter().zip(&page.gauges).all(|(last, own)| last.name == own.name);
    if !same {
        // Another set of numbers is no news about any of them.
        changed.clear();
    }
    changed.resize(page.gauges.len(), f64::MIN);
    if same {
        for (index, (last, own)) in last.gauges.iter().zip(&page.gauges).enumerate() {
            // A clock changes all the time.
            if last.now != own.now && own.shape != Shape::Clock && own.name != "Time" {
                changed[index] = now;
            }
        }
    }
}

/// Whether a number still fades.
pub(super) fn moves(follow: &Follow, now: f64) -> bool {
    now < follow.hurt + HURT || follow.changed.iter().any(|at| now < at + FRESH)
}

/// Draws a page without its heading into the large place and the one below it.
pub(super) fn draw(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    (page, color): (&Page, Color),
    ([place, below], shown): ([Rect; 2], f32),
    now: f64,
) {
    if page.chart.is_some() {
        let mut map = place;
        if !page.team.is_empty() {
            // Both: the map keeps the larger part.
            map.w = (MAP_PART * place.w).round();
            let left = map.x + map.w + 8.0 * c;
            let rest = Rect::new(left, place.y, place.x + place.w - left, place.h);
            team(p, (t, c), &page.team, rest, 1, shown);
        }
        super::map(app, p, (t, c), color, (map, shown), now);
        strip(app, p, (t, c), &page.gauges, (below, shown), now);
    } else if !page.team.is_empty() {
        if page.gauges.is_empty() {
            let place = Rect::new(place.x, place.y, place.w, below.y + below.h - place.y);
            team(p, (t, c), &page.team, place, columns(page.team.len()), shown);
        } else {
            team(p, (t, c), &page.team, place, columns(page.team.len()), shown);
            strip(app, p, (t, c), &page.gauges, (below, shown), now);
        }
    } else if page.goals.is_empty() {
        let place = Rect::new(place.x, place.y, place.w, below.y + below.h - place.y);
        board(app, p, (t, c), &page.gauges, (place, shown), now);
    } else {
        board(app, p, (t, c), &page.gauges, (place, shown), now);
        goals(p, (t, c), &page.goals, (below, shown));
    }
}

/// A few numbers on the card below the floating game.
pub(super) fn small(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    page: &Page,
    (place, shown): (Rect, f32),
    now: f64,
) {
    strip(app, p, (t, c), &page.gauges, (place, shown), now);
}

/// Next to the name of the place, one dot for each thing to collect, where they have no other room.
pub(super) fn pips(
    p: &mut Painter,
    (t, c): (&Theme, f32),
    page: &Page,
    (left, y): (f32, f32),
    (room, shown): (f32, f32),
) {
    if page.team.is_empty() || page.goals.is_empty() {
        return;
    }
    let (half, step) = (2.9 * c, 9.0 * c);
    if step * page.goals.len() as f32 > room {
        return;
    }
    for (index, goal) in page.goals.iter().enumerate() {
        let x = left + (index as f32 + 0.5) * step;
        let dot = Rect::new(x - half, y - half, 2.0 * half, 2.0 * half);
        if goal.done {
            p.fill(dot, half, t.ink.alpha(0.95 * shown));
        } else {
            p.stroke(dot, half, 1.0 * c, t.muted.alpha(0.6 * shown));
        }
    }
}

fn glass(p: &mut Painter, (t, c): (&Theme, f32), place: Rect, round: f32, shown: f32) {
    let glass = t.panel.mix(Color::BLACK, 0.25);
    p.gradient(place, round, glass.alpha(0.9 * shown), glass.alpha(0.76 * shown));
    p.stroke(place.inset(0.6 * c), round - 0.6 * c, 1.1 * c, Color::WHITE.alpha(0.14 * shown));
}

/// A number as it is written.
fn number(gauge: &Gauge) -> String {
    match gauge.shape {
        Shape::Clock => {
            let (hours, minutes, seconds) = (gauge.now / 3600, gauge.now / 60 % 60, gauge.now % 60);
            if hours > 0 {
                format!("{hours}:{minutes:02}:{seconds:02}")
            } else {
                format!("{minutes}:{seconds:02}")
            }
        }
        Shape::Hearts(each) => {
            let each = u32::from(each);
            let whole = gauge.now / each;
            match gauge.now % each * 4 / each {
                1 => format!("{whole}\u{bc}"),
                2 => format!("{whole}\u{bd}"),
                3 => format!("{whole}\u{be}"),
                _ => whole.to_string(),
            }
        }
        _ if gauge.now >= 10_000 => {
            // Large numbers are easier to read in groups.
            let text = gauge.now.to_string();
            let first = text.len() % 3;
            let mut out = String::new();
            for (index, digit) in text.chars().enumerate() {
                if index > 0 && index % 3 == first {
                    out.push(' ');
                }
                out.push(digit);
            }
            out
        }
        _ => gauge.now.to_string(),
    }
}

/// The color of a number: red while health is lost or low, and brighter just after a change.
fn ink(app: &App, t: &Theme, index: usize, gauge: &Gauge, now: f64) -> Color {
    let vital = index == 0 && matches!(gauge.shape, Shape::Hearts(_) | Shape::Bar);
    if vital {
        let hurt = 1.0 - ((now - app.follow.hurt) / HURT).clamp(0.0, 1.0) as f32;
        let low = gauge.most > 0 && gauge.now * 5 <= gauge.most;
        let red = HEART.mix(Color::WHITE, 0.3);
        return t.ink.mix(red, if low { 1.0 } else { hurt });
    }
    t.ink.mix(t.cursor, 0.75 * fresh(app, index, now))
}

fn fresh(app: &App, index: usize, now: f64) -> f32 {
    let at = app.follow.changed.get(index).copied().unwrap_or(f64::MIN);
    1.0 - ((now - at) / FRESH).clamp(0.0, 1.0) as f32
}

/// The numbers in one line below a map or a team, the first one with the most room.
fn strip(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    gauges: &[Gauge],
    (place, shown): (Rect, f32),
    now: f64,
) {
    let Some(first) = gauges.first() else { return };
    glass(p, (t, c), place, 16.0 * c, shown);
    let inner =
        Rect::new(place.x + 6.0 * c, place.y + 7.0 * c, place.w - 12.0 * c, place.h - 14.0 * c);
    let least = 58.0 * c;
    let main = match first.shape {
        Shape::Hearts(_) => 132.0 * c,
        Shape::Bar => 118.0 * c,
        _ => 0.0,
    };
    let rest = &gauges[usize::from(main > 0.0)..];
    let fits = ((inner.w - main) / least) as usize;
    let count = rest.len().min(fits.max(1));
    // Few tiles leave more room for the hearts, but never get wider than they need.
    let each = if count == 0 { 0.0 } else { ((inner.w - main) / count as f32).min(150.0 * c) };
    let end = if main > 0.0 { place.x + place.w - 6.0 * c - each * count as f32 } else { inner.x };
    if main > 0.0 {
        let area = Rect::new(inner.x + 8.0 * c, inner.y, end - inner.x - 14.0 * c, inner.h);
        vital(app, p, (t, c), first, (area, shown), now);
    }
    let each = if main > 0.0 { each } else { inner.w / count.max(1) as f32 };
    for (index, gauge) in rest.iter().take(count).enumerate() {
        let x = end + index as f32 * each;
        let key = Rect::new(x + 2.5 * c, inner.y, each - 5.0 * c, inner.h);
        let place = index + usize::from(main > 0.0);
        tile(
            p,
            (t, c),
            gauge,
            (key, shown),
            (ink(app, t, place, gauge, now), fresh(app, place, now)),
        );
    }
}

/// Health: hearts, or a number with a bar.
fn vital(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    gauge: &Gauge,
    (place, shown): (Rect, f32),
    now: f64,
) {
    let ink = ink(app, t, 0, gauge, now);
    let label = Rect::new(place.x, place.y, place.w, 15.0 * c);
    p.quiet_fit(11.4 * c, label, Align::Left, t.muted.alpha(shown), gauge.name);
    let left = place.y + 17.0 * c;
    let high = place.y + place.h - left;
    if let Shape::Hearts(each) = gauge.shape {
        let each = u32::from(each);
        let count = gauge.most.max(gauge.now).div_ceil(each).clamp(1, 2 * HEARTS);
        let lines = count.div_ceil(HEARTS);
        let across = count.min(HEARTS) as f32;
        let step = (place.w / across).min(high / lines as f32).min(26.0 * c);
        let color = HEART.mix(Color::WHITE, 0.12);
        // Its parts overlap, so it can't be faint itself.
        let empty = t.panel.mix(t.muted, 0.32);
        for index in 0..count {
            let (line, column) = (index / HEARTS, index % HEARTS);
            let x = place.x + (column as f32 + 0.5) * step;
            let y = left + (high - step * lines as f32) / 2.0 + (line as f32 + 0.5) * step;
            let full = gauge.now.saturating_sub(index * each).min(each) as f32 / each as f32;
            heart(p, (x, y), 0.42 * step, (empty.alpha(shown), color.alpha(shown)), full);
        }
        return;
    }
    let text = number(gauge);
    let px = 30.0 * c;
    let base = left + 25.0 * c;
    let wide = p.text(px, place.x, base, Align::Left, ink.alpha(shown), &text);
    if gauge.most > 0 {
        let of = format!("of {}", gauge.most);
        p.quiet(11.4 * c, place.x + wide + 7.0 * c, base, Align::Left, t.muted.alpha(shown), &of);
        let line = Rect::new(place.x, place.y + place.h - 8.0 * c, place.w, 6.0 * c);
        bar(p, line, gauge.now as f32 / gauge.most as f32, (t, ink), shown);
    }
}

fn bar(p: &mut Painter, place: Rect, part: f32, (t, ink): (&Theme, Color), shown: f32) {
    let round = place.h / 2.0;
    p.fill(place, round, t.muted.alpha(0.24 * shown));
    let part = part.clamp(0.0, 1.0);
    if part > 0.0 {
        let long = (place.w * part).max(place.h);
        p.fill(Rect::new(place.x, place.y, long, place.h), round, ink.alpha(shown));
    }
}

/// A heart of two circles and a diamond, filled from its left.
fn heart(p: &mut Painter, (x, y): (f32, f32), half: f32, (empty, full): (Color, Color), part: f32) {
    let draw = |p: &mut Painter, color: Color| {
        // The circles sit on the upper sides of the diamond, so its corner is their middle.
        let round = 0.56 * half;
        let middle = y - 0.3 * half;
        for side in [-1.0, 1.0] {
            let spot =
                Rect::new(x + side * 0.44 * half - round, middle - round, 2.0 * round, 2.0 * round);
            p.ellipse(spot, color);
        }
        p.diamond((x, y + 0.03 * half), 0.86 * half, color);
    };
    if part < 1.0 {
        draw(p, empty);
    }
    if part > 0.0 {
        let own = Rect::new(x - 1.2 * half, y - 1.2 * half, 2.4 * half * part, 2.4 * half);
        let before = p.clip(own);
        draw(p, full);
        p.unclip(before);
    }
}

/// The name of a number. A long one gets smaller before it is cut.
fn called(p: &mut Painter, px: f32, place: Rect, color: Color, name: &str) {
    let wide = p.fonts.width(px.round(), name);
    let px = if wide > place.w { (px * (place.w / wide).max(0.74)).floor() } else { px };
    p.quiet_fit(px, place, Align::Left, color, name);
}

/// One number on glass of its own.
fn tile(
    p: &mut Painter,
    (t, c): (&Theme, f32),
    gauge: &Gauge,
    (key, shown): (Rect, f32),
    (ink, fresh): (Color, f32),
) {
    let round = 11.0 * c;
    p.fill(key, round, t.row.mix(t.cursor, 0.16 * fresh).alpha(0.5 * shown));
    let side = 7.0 * c;
    let bars = gauge.shape == Shape::Bar && gauge.most > 0;
    let most = gauge.most > 0 && !bars && !matches!(gauge.shape, Shape::Hearts(_));
    let of = if most { format!("of {}", gauge.most) } else { String::new() };
    let text = number(gauge);
    if key.h < 46.0 * c && key.w > 110.0 * c {
        // Low and wide: the name to the left, and the number to the right.
        let middle = key.y + key.h / 2.0 - if bars { 4.0 * c } else { 0.0 };
        let mut end = key.x + key.w - side - 2.0 * c;
        if most {
            let base = middle + 7.0 * c;
            end -= p.quiet(10.4 * c, end, base, Align::Right, t.muted.alpha(shown), &of) + 5.0 * c;
        }
        let px = (0.6 * key.h).min(22.0 * c);
        let wide = p.text(px, end, middle + 0.36 * px, Align::Right, ink.alpha(shown), &text);
        let left = key.x + side + 2.0 * c;
        let name = Rect::new(left, middle - 8.0 * c, end - wide - 6.0 * c - left, 16.0 * c);
        called(p, 11.8 * c, name, t.muted.alpha(shown), gauge.name);
        if bars {
            let line =
                Rect::new(left, key.y + key.h - 10.0 * c, key.w - 2.0 * side - 4.0 * c, 4.5 * c);
            bar(p, line, gauge.now as f32 / gauge.most as f32, (t, ink), shown);
        }
        return;
    }
    let line = Rect::new(key.x + side, key.y + 4.0 * c, key.w - 2.0 * side, 15.0 * c);
    called(p, 11.4 * c, line, t.muted.alpha(shown), gauge.name);
    // On a large tile the limit stands behind the number, on a small one below it.
    let behind = most && key.h > 80.0 * c;
    let foot = if bars {
        12.0
    } else if most && !behind {
        14.0
    } else {
        5.0
    } * c;
    let room = key.y + key.h - foot - line.y - line.h;
    // As large as the tile allows, in steps, so that a number that changes keeps its size.
    let widest = p.fonts.width(10.0, &wide(gauge, &text)).max(1.0);
    let after = if behind { p.fonts.width((12.4 * c).round(), &of) + 6.0 * c } else { 0.0 };
    let px = (0.92 * room).min(10.0 * (line.w - after) / widest).min(44.0 * c).max(8.0 * c);
    let base = line.y + line.h + (room + 0.72 * px) / 2.0;
    let long = p.text(px, line.x, base, Align::Left, ink.alpha(shown), &text);
    if behind {
        let x = line.x + long + 6.0 * c;
        p.quiet(12.4 * c, x, base, Align::Left, t.muted.alpha(shown), &of);
        return;
    }
    let base = key.y + key.h - 6.0 * c;
    if bars {
        let line = Rect::new(line.x, base - 4.0 * c, line.w, 4.5 * c);
        bar(p, line, gauge.now as f32 / gauge.most as f32, (t, ink), shown);
    } else if most {
        p.quiet(10.4 * c, line.x, base, Align::Left, t.muted.alpha(shown), &of);
    }
}

/// A text as long as this number can get before its size has to change.
fn wide(gauge: &Gauge, text: &str) -> String {
    let most = if gauge.most > 0 { gauge.most.to_string().len() } else { 2 };
    let digits = text.chars().count().max(most).max(2);
    text.chars()
        .filter(|c| !c.is_ascii_digit())
        .chain("0".repeat(digits).chars())
        .take(digits)
        .collect()
}

/// Numbers alone, on tiles as large as they fit.
fn board(
    app: &App,
    p: &mut Painter,
    (t, c): (&Theme, f32),
    gauges: &[Gauge],
    (place, shown): (Rect, f32),
    now: f64,
) {
    let mut place = place;
    let gap = 7.0 * c;
    let mut rest = gauges;
    if let Some((first, others)) = gauges.split_first().filter(|_| health_first(gauges)) {
        let high = 66.0 * c;
        let line = Rect::new(place.x, place.y, place.w, high);
        glass(p, (t, c), line, 16.0 * c, shown);
        vital(app, p, (t, c), first, (line.inset(8.0 * c).offset(3.0 * c, 0.0), shown), now);
        place = Rect::new(place.x, place.y + high + gap, place.w, place.h - high - gap);
        rest = others;
    }
    let count = rest.len().min(9);
    if count == 0 {
        return;
    }
    let lines = match count {
        1..=3 => 1,
        4..=8 => 2,
        _ => 3,
    };
    let across = count.div_ceil(lines);
    let high = ((place.h - gap * (lines as f32 - 1.0)) / lines as f32).min(118.0 * c);
    // With few of them the tiles stand in the middle.
    let top = place.y + (place.h - high * lines as f32 - gap * (lines as f32 - 1.0)) / 2.0;
    let skip = gauges.len() - rest.len();
    for (index, gauge) in rest.iter().take(count).enumerate() {
        let (line, column) = (index / across, index % across);
        // The last line can have fewer, and those get wider.
        let here = if line + 1 == lines { count - line * across } else { across };
        let wide = (place.w - gap * (here as f32 - 1.0)) / here as f32;
        let key = Rect::new(
            place.x + column as f32 * (wide + gap),
            top + line as f32 * (high + gap),
            wide,
            high,
        );
        glass(p, (t, c), key, 11.0 * c, shown);
        let index = index + skip;
        tile(
            p,
            (t, c),
            gauge,
            (key, shown),
            (ink(app, t, index, gauge, now), fresh(app, index, now)),
        );
    }
}

fn health_first(gauges: &[Gauge]) -> bool {
    gauges.first().is_some_and(|first| matches!(first.shape, Shape::Hearts(_) | Shape::Bar))
}

fn columns(mates: usize) -> usize {
    match mates {
        0 | 1 => 1,
        3 => 3,
        _ => 2,
    }
}

/// Everybody in the team with their name, level and health.
fn team(
    p: &mut Painter,
    (t, c): (&Theme, f32),
    team: &[Mate],
    place: Rect,
    across: usize,
    shown: f32,
) {
    let lines = team.len().div_ceil(across).max(1);
    let gap = 6.0 * c;
    let wide = (place.w - gap * (across as f32 - 1.0)) / across as f32;
    let high = (place.h - gap * (lines as f32 - 1.0)) / lines as f32;
    for (index, mate) in team.iter().enumerate() {
        let (line, column) = (index / across, index % across);
        let own = Rect::new(
            place.x + column as f32 * (wide + gap),
            place.y + line as f32 * (high + gap),
            wide,
            high,
        );
        one(p, (t, c), mate, own, shown);
    }
}

fn one(p: &mut Painter, (t, c): (&Theme, f32), mate: &Mate, place: Rect, shown: f32) {
    // Something like an egg has no health to lose.
    let counts = mate.health.most > 0;
    let gone = counts && mate.health.now == 0;
    glass(p, (t, c), place, (0.3 * place.h).min(14.0 * c), shown);
    let shown = if gone { 0.5 * shown } else { shown };
    // Many of them share the height, and then the words come closer.
    let tight = place.h < 44.0 * c;
    let side = 11.0 * c;
    let (left, wide) = (place.x + side, place.w - 2.0 * side);
    let part = f32::from(mate.health.now) / f32::from(mate.health.most.max(1));
    let color = if part > 0.5 {
        Color::hex(0x55c98a)
    } else if part > 0.2 {
        Color::hex(0xe8b84a)
    } else {
        HEART.mix(Color::WHITE, 0.2)
    };
    let health =
        if counts { format!("{} / {}", mate.health.now, mate.health.most) } else { String::new() };
    let level = if mate.level > 0 { format!("Lv {}", mate.level) } else { String::new() };
    if tight {
        let middle = place.y + 0.5 * place.h;
        let line = Rect::new(left, middle - 15.0 * c, wide, 14.0 * c);
        let room = p.quiet(
            10.4 * c,
            left + wide,
            line.y + 11.0 * c,
            Align::Right,
            t.muted.alpha(shown),
            &level,
        );
        let name = Rect::new(line.x, line.y, line.w - room - 6.0 * c, line.h);
        p.text_fit(12.4 * c, name, Align::Left, t.ink.alpha(shown), &mate.name);
        let room = p.quiet(
            10.4 * c,
            left + wide,
            middle + 11.0 * c,
            Align::Right,
            t.ink.alpha(shown),
            &health,
        );
        let line = Rect::new(left, middle + 5.0 * c, wide - room - 8.0 * c, 5.0 * c);
        if counts {
            bar(p, line, part, (t, color), shown);
        }
        return;
    }
    // The three lines stand in the middle of the card, with more air on a larger one.
    let air = ((place.h - 44.0 * c) / 40.0 / c).clamp(0.0, 1.0);
    let px = mix(14.0, 18.0, air) * c;
    let high = mix(38.0, 58.0, air) * c;
    let top = place.y + (place.h - high) / 2.0;
    let base = top + 0.86 * px;
    let room = p.quiet(11.4 * c, left + wide, base, Align::Right, t.muted.alpha(shown), &level);
    let name = Rect::new(left, top, wide - room - 6.0 * c, 1.2 * px);
    p.text_fit(px, name, Align::Left, t.ink.alpha(shown), &mate.name);
    let line = Rect::new(left, top + mix(19.0, 29.0, air) * c, wide, 6.0 * c);
    if counts {
        bar(p, line, part, (t, color), shown);
    }
    p.quiet(11.4 * c, left, top + high - 1.0 * c, Align::Left, t.ink.alpha(0.9 * shown), &health);
}

/// What was collected once, each with its name, and faint while it is still missing.
fn goals(p: &mut Painter, (t, c): (&Theme, f32), goals: &[Goal], (place, shown): (Rect, f32)) {
    glass(p, (t, c), place, 16.0 * c, shown);
    let inner = place.inset(7.0 * c);
    // Smaller until all of them fit.
    let mut px = 11.4 * c;
    let mut lines = Vec::new();
    for _ in 0..8 {
        lines = flow(p, goals, px, inner.w);
        if lines.len() as f32 * 1.72 * px <= inner.h {
            break;
        }
        px *= 0.93;
    }
    let step = (inner.h / lines.len().max(1) as f32).min(2.1 * px);
    let top = inner.y + (inner.h - step * lines.len() as f32) / 2.0;
    for (row, line) in lines.iter().enumerate() {
        let long: f32 =
            line.iter().map(|(_, wide)| wide).sum::<f32>() + 0.4 * px * (line.len() as f32 - 1.0);
        let mut x = inner.x + (inner.w - long) / 2.0;
        let y = top + row as f32 * step;
        for (index, wide) in line {
            let goal = &goals[*index];
            let chip = Rect::new(x, y + 0.5 * (step - 1.56 * px), *wide, 1.56 * px);
            if goal.done {
                p.fill(chip, chip.h / 2.0, t.row.mix(t.ink, 0.22).alpha(0.9 * shown));
            } else {
                p.stroke(
                    chip.inset(0.4 * c),
                    chip.h / 2.0 - 0.4 * c,
                    0.8 * c,
                    t.muted.alpha(0.24 * shown),
                );
            }
            let ink = if goal.done { t.ink.alpha(shown) } else { t.muted.alpha(0.6 * shown) };
            p.quiet(px, x + wide / 2.0, chip.y + 1.12 * px, Align::Center, ink, goal.name);
            x += wide + 0.4 * px;
        }
    }
}

/// Which of them go into each line, and how wide each is.
fn flow(p: &Painter, goals: &[Goal], px: f32, room: f32) -> Vec<Vec<(usize, f32)>> {
    let mut lines: Vec<Vec<(usize, f32)>> = vec![Vec::new()];
    let mut used = 0.0;
    for (index, goal) in goals.iter().enumerate() {
        let wide = p.fonts.width(px, goal.name) + 1.4 * px;
        if used > 0.0 && used + 0.4 * px + wide > room {
            lines.push(Vec::new());
            used = 0.0;
        }
        used += wide + if used > 0.0 { 0.4 * px } else { 0.0 };
        if let Some(line) = lines.last_mut() {
            line.push((index, wide));
        }
    }
    lines
}
