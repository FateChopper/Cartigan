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
        for t in themes {
            count += 1;
            let mut checks = Vec::new();
            for kind in [Kind::Toast, Kind::Notice] {
                let look = look(&t, kind);
                let under = grounds(&t, plate(&t, kind)).to_vec();
                checks.push(("message", look.ink, under.clone()));
                if kind == Kind::Notice {
                    checks.push(("notice body", look.soft, under));
                }
            }
            for near in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let look = row_look(&t, near);
                let under = row_text(&t, near).1.to_vec();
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
        assert_eq!(plate(&t, Kind::Toast), expected.0);
        assert_eq!(look(&t, Kind::Toast).ink, expected.1);
        assert_eq!(plate(&t, Kind::Notice), t.panel);
    }
    let blossom = dressed((ThemeName::Light, 2, 0, Wallpaper::Blossom, Outfit::Classic));
    assert!(!original(&blossom));
    assert_eq!(look(&blossom, Kind::Toast).ink, blossom.ink);
}
