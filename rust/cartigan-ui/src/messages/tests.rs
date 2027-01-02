use super::*;
use crate::dress::dressed;
use crate::scene::Wallpaper;
use crate::theme::FOLDERS;

#[test]
fn messages_can_be_read_in_every_theme() {
    let mut failures = Vec::new();
    let mut count = 0;
    for outfit in Outfit::ALL {
        let mut themes = Vec::new();
        for name in ThemeName::ALL {
            let base = outfit.base().unwrap_or(name);
            for hue in 0..=FOLDERS.len() {
                // Every color, every accent, and both when they are the same.
                themes.push(dressed((base, hue, 0, Wallpaper::Waves, outfit)));
                themes.push(dressed((base, 0, hue, Wallpaper::Waves, outfit)));
                themes.push(dressed((base, hue, hue, Wallpaper::Waves, outfit)));
            }
            if outfit != Outfit::Classic {
                break;
            }
        }
        if let Some(night) = outfit.night() {
            themes.push(night);
            for (_, rgb) in FOLDERS {
                themes.push(night.colored(Color::hex(rgb)));
            }
        }
        let mut lowest = f32::MAX;
        let mut cache = Cache::default();
        for t in themes {
            count += 1;
            let is_original = original(&t);
            let looks = cache.get((t.name, 0, 0, Wallpaper::Waves, t.outfit), &t);
            let mut checks = Vec::new();
            for kind in [Kind::Toast, Kind::Notice] {
                let i = if kind == Kind::Toast { 0 } else { 1 };
                let look = looks.messages[i];
                let under = grounds(&t, looks.plates[i], is_original).to_vec();
                checks.push(("message", look.ink, under.clone()));
                if kind == Kind::Notice {
                    checks.push(("notice body", look.soft, under));
                }
            }
            for near in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let look = row_look(&t, &looks, near);
                let under = row_text(&t, near, is_original).1.to_vec();
                checks.push(("list title", look.ink, under.clone()));
                checks.push(("list body", look.soft, under));
            }
            for (what, text, under) in checks {
                let ratio = contrast(text, &under);
                lowest = lowest.min(ratio);
                if ratio < 4.5 {
                    failures.push(format!(
                        "{outfit:?} {:?}: {what} {ratio:.2}, text {:?}, under {:?}",
                        t.name, text, under
                    ));
                }
            }
        }
        println!("{outfit:?}: lowest contrast {lowest:.2}");
    }
    println!("{count} themes");
    assert!(
        failures.is_empty(),
        "{} failures:\r\n{}",
        failures.len(),
        failures.iter().take(30).cloned().collect::<Vec<_>>().join("\r\n")
    );
}

#[test]
fn original_classic_messages_stay_as_they_were() {
    for name in ThemeName::ALL {
        let t = dressed((name, 0, 0, Wallpaper::Blossom, Outfit::Classic));
        assert!(original(&t));
        let expected = if name == ThemeName::Light {
            (t.ink, t.panel)
        } else {
            (t.panel.mix(Color::WHITE, 0.2), t.ink)
        };
        assert_eq!(plate(&t, Kind::Toast, true), expected.0);
        assert_eq!(Looks::new(&t).messages[0].ink, expected.1);
        assert_eq!(plate(&t, Kind::Notice, true), t.panel);
    }
    let blossom = dressed((ThemeName::Light, 2, 0, Wallpaper::Blossom, Outfit::Classic));
    assert!(!original(&blossom));
    assert_eq!(Looks::new(&blossom).messages[0].ink, blossom.ink);
}

#[test]
fn cached_message_looks_are_the_same_as_fresh_ones() {
    let mut app =
        crate::app::App::new(crate::prefs::Prefs::default(), crate::text::Fonts::new(None));
    let mut now = 0.0;
    let mut previous: Option<Theme> = None;
    for outfit in Outfit::ALL {
        for name in ThemeName::ALL {
            app.prefs.outfit = outfit;
            app.prefs.theme = name;
            for (hue, wallpaper) in [(0, Wallpaper::Waves), (2, Wallpaper::Picture)] {
                app.prefs.hue = hue;
                app.prefs.wallpaper = wallpaper;
                now += 1.0;
                app.follow_dress(now);
                // Halfway from the theme before, and then the theme itself.
                app.follow_dress(now + 0.2);
                let between = app.theme();
                app.follow_dress(now + 0.6);
                let settled = app.theme();
                for t in [between, settled].into_iter().chain(previous) {
                    let first = app.message_looks(&t);
                    let again = app.message_looks(&t);
                    let fresh = Looks::new(&t);
                    assert_eq!(first, fresh, "{outfit:?} {name:?}");
                    assert_eq!(again, fresh, "{outfit:?} {name:?}");
                    let is_original = original(&t);
                    assert_eq!(again.original, is_original);
                    for (i, kind) in [Kind::Toast, Kind::Notice].into_iter().enumerate() {
                        let plate = plate(&t, kind, is_original);
                        assert_eq!(again.plates[i], plate);
                        assert_eq!(again.messages[i], look(&t, kind, plate, is_original));
                    }
                    for near in [0.0, 0.25, 0.5, 0.75, 1.0] {
                        assert_eq!(
                            again.row(&t, near),
                            solve_row(&t, near, is_original),
                            "{outfit:?} {name:?} {near}"
                        );
                    }
                }
                previous = Some(settled);
            }
        }
    }

    // The same key gives back what was kept, and another key solves it again.
    let mut cache = Cache::default();
    let key = (ThemeName::Dark, 0, 0, Wallpaper::Waves, Outfit::Drops);
    let t = dressed(key);
    let fresh = cache.get(key, &t);
    let mut marker = fresh;
    marker.original = !marker.original;
    cache.kept = Some((key, t, marker));
    assert_eq!(cache.get(key, &t), marker);
    let other = (ThemeName::Dark, 0, 0, Wallpaper::Silk, Outfit::Drops);
    assert_eq!(cache.get(other, &t), fresh);
}
