//! Window size classes, foldable posture/hinge state, and single-window layout choice.
//!
//! Only applies in single-window mode (`App.alone.is_some()`). On two-display handhelds like the
//! AYN Thor, each half has its own physical display and this module is inactive.

use crate::geometry::Rect;

/// Width breakpoints in dp for Material / Android window size classes.
const WIDTH_MEDIUM_DP: f32 = 600.0;
const WIDTH_EXPANDED_DP: f32 = 840.0;
/// Height breakpoints in dp for Material / Android window size classes.
const HEIGHT_MEDIUM_DP: f32 = 480.0;
const HEIGHT_EXPANDED_DP: f32 = 900.0;
/// Minimum usable size in dp for each half of a book or tabletop split.
const MIN_HALF_WIDTH_DP: f32 = 240.0;
const MIN_HALF_HEIGHT_DP: f32 = 200.0;

/// Material / Android window size class bucket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeClass {
    Compact,
    Medium,
    Expanded,
}

/// Width and height size classes computed from density-independent pixels (dp).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSizeClass {
    pub width: SizeClass,
    pub height: SizeClass,
}

impl WindowSizeClass {
    /// Width breakpoints in dp: `< 600` Compact, `600..840` Medium, `>= 840` Expanded.
    /// Height breakpoints in dp: `< 480` Compact, `480..900` Medium, `>= 900` Expanded.
    pub fn from_dp(width_dp: f32, height_dp: f32) -> Self {
        let width = if width_dp < WIDTH_MEDIUM_DP {
            SizeClass::Compact
        } else if width_dp < WIDTH_EXPANDED_DP {
            SizeClass::Medium
        } else {
            SizeClass::Expanded
        };
        let height = if height_dp < HEIGHT_MEDIUM_DP {
            SizeClass::Compact
        } else if height_dp < HEIGHT_EXPANDED_DP {
            SizeClass::Medium
        } else {
            SizeClass::Expanded
        };
        Self { width, height }
    }

    /// Computes size classes from window pixels and display density.
    /// Falls back to density `1.0` if `density` is not positive and finite.
    pub fn from_pixels(width_px: f32, height_px: f32, density: f32) -> Self {
        let scale = sanitize_density(density);
        Self::from_dp(width_px / scale, height_px / scale)
    }
}

/// Orientation of a foldable hinge (`FoldingFeature.Orientation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldOrientation {
    /// Hinge runs vertically (left/right halves, book posture).
    Vertical,
    /// Hinge runs horizontally (top/bottom halves, tabletop posture).
    Horizontal,
}

/// Physical state of a foldable hinge (`FoldingFeature.State`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldState {
    Flat,
    HalfOpened,
}

/// Folding feature reported by Jetpack WindowManager (`FoldingFeature`), with bounds in
/// surface pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hinge {
    pub orientation: FoldOrientation,
    pub state: FoldState,
    pub separating: bool,
    pub occluding: bool,
    pub bounds: Rect,
}

/// Derived foldable posture used for layout selection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Posture {
    Flat,
    Book { hinge: Rect, occluding: bool },
    Tabletop { hinge: Rect, occluding: bool },
}

impl Posture {
    /// Derives posture from an optional folding feature.
    pub fn from_hinge(hinge: Option<&Hinge>) -> Self {
        let Some(hinge) = hinge else {
            return Self::Flat;
        };
        if hinge.state != FoldState::HalfOpened && !hinge.separating {
            return Self::Flat;
        }
        match hinge.orientation {
            FoldOrientation::Vertical => {
                Self::Book { hinge: hinge.bounds, occluding: hinge.occluding }
            }
            FoldOrientation::Horizontal => {
                Self::Tabletop { hinge: hinge.bounds, occluding: hinge.occluding }
            }
        }
    }
}

/// Layout chosen for a single window given its size class and foldable posture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FoldLayout {
    /// Reuse Cartigan's existing single-screen (`alone`) layout.
    SingleScreen,
    /// Dual-screen split across a vertical hinge (book posture).
    BookSplit { left: Rect, right: Rect },
    /// Dual-screen split across a horizontal hinge (tabletop posture).
    TabletopSplit { top: Rect, bottom: Rect },
}

impl FoldLayout {
    /// Chooses the layout for a single window of `window` pixels at `density`.
    pub fn choose(window: (f32, f32), density: f32, posture: Posture) -> Self {
        let (w, h) = window;
        if w <= 0.0 || h <= 0.0 {
            return Self::SingleScreen;
        }
        let size_class = WindowSizeClass::from_pixels(w, h, density);
        let scale = sanitize_density(density);
        let min_w = MIN_HALF_WIDTH_DP * scale;
        let min_h = MIN_HALF_HEIGHT_DP * scale;
        match posture {
            Posture::Flat => Self::SingleScreen,
            Posture::Book { hinge, occluding } => {
                if size_class.width == SizeClass::Compact {
                    return Self::SingleScreen;
                }
                let (left_w, right_x) = if occluding {
                    (hinge.x.clamp(0.0, w), (hinge.x + hinge.w.max(0.0)).clamp(0.0, w))
                } else {
                    let mid = (hinge.x + hinge.w.max(0.0) * 0.5).round().clamp(0.0, w);
                    (mid, mid)
                };
                let right_w = (w - right_x).max(0.0);
                if left_w >= min_w && right_w >= min_w && h >= min_h {
                    Self::BookSplit {
                        left: Rect::new(0.0, 0.0, left_w, h),
                        right: Rect::new(right_x, 0.0, right_w, h),
                    }
                } else {
                    Self::SingleScreen
                }
            }
            Posture::Tabletop { hinge, occluding } => {
                if size_class.height == SizeClass::Compact {
                    return Self::SingleScreen;
                }
                let (top_h, bottom_y) = if occluding {
                    (hinge.y.clamp(0.0, h), (hinge.y + hinge.h.max(0.0)).clamp(0.0, h))
                } else {
                    let mid = (hinge.y + hinge.h.max(0.0) * 0.5).round().clamp(0.0, h);
                    (mid, mid)
                };
                let bottom_h = (h - bottom_y).max(0.0);
                if top_h >= min_h && bottom_h >= min_h && w >= min_w {
                    Self::TabletopSplit {
                        top: Rect::new(0.0, 0.0, w, top_h),
                        bottom: Rect::new(0.0, bottom_y, w, bottom_h),
                    }
                } else {
                    Self::SingleScreen
                }
            }
        }
    }
}

pub(crate) fn sanitize_density(density: f32) -> f32 {
    if density.is_finite() && density > 0.0 { density } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, LibraryState, Panel, Screen, Tab, View};
    use crate::prefs::Prefs;
    use crate::text::Fonts;
    use cartigan_core::game::Game;

    #[test]
    fn window_size_class_breakpoints() {
        assert_eq!(
            WindowSizeClass::from_dp(599.9, 479.9),
            WindowSizeClass { width: SizeClass::Compact, height: SizeClass::Compact }
        );
        assert_eq!(
            WindowSizeClass::from_dp(600.0, 480.0),
            WindowSizeClass { width: SizeClass::Medium, height: SizeClass::Medium }
        );
        assert_eq!(
            WindowSizeClass::from_dp(839.9, 899.9),
            WindowSizeClass { width: SizeClass::Medium, height: SizeClass::Medium }
        );
        assert_eq!(
            WindowSizeClass::from_dp(840.0, 900.0),
            WindowSizeClass { width: SizeClass::Expanded, height: SizeClass::Expanded }
        );
        assert_eq!(
            WindowSizeClass::from_pixels(904.0, 2316.0, 2.625),
            WindowSizeClass { width: SizeClass::Compact, height: SizeClass::Medium }
        );
        assert_eq!(
            WindowSizeClass::from_pixels(1812.0, 2176.0, 2.625),
            WindowSizeClass { width: SizeClass::Medium, height: SizeClass::Medium }
        );
        assert_eq!(
            WindowSizeClass::from_pixels(500.0, 500.0, 0.0),
            WindowSizeClass { width: SizeClass::Compact, height: SizeClass::Medium }
        );
        assert_eq!(
            WindowSizeClass::from_pixels(900.0, 500.0, f32::NAN),
            WindowSizeClass { width: SizeClass::Expanded, height: SizeClass::Medium }
        );
    }

    #[test]
    fn posture_from_hinge_cases() {
        assert_eq!(Posture::from_hinge(None), Posture::Flat);

        let flat_hinge = Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::Flat,
            separating: false,
            occluding: false,
            bounds: Rect::new(906.0, 0.0, 0.0, 2176.0),
        };
        assert_eq!(Posture::from_hinge(Some(&flat_hinge)), Posture::Flat);

        let sep_flat = Hinge { separating: true, ..flat_hinge };
        assert_eq!(
            Posture::from_hinge(Some(&sep_flat)),
            Posture::Book { hinge: flat_hinge.bounds, occluding: false }
        );

        let book = Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: true,
            bounds: Rect::new(890.0, 0.0, 32.0, 2176.0),
        };
        assert_eq!(
            Posture::from_hinge(Some(&book)),
            Posture::Book { hinge: book.bounds, occluding: true }
        );

        let tabletop = Hinge {
            orientation: FoldOrientation::Horizontal,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: false,
            bounds: Rect::new(0.0, 1088.0, 1812.0, 0.0),
        };
        assert_eq!(
            Posture::from_hinge(Some(&tabletop)),
            Posture::Tabletop { hinge: tabletop.bounds, occluding: false }
        );
    }

    #[test]
    fn layout_choice_from_size_and_posture() {
        // Compact width stays SingleScreen even with a vertical hinge.
        let compact_book =
            Posture::Book { hinge: Rect::new(450.0, 0.0, 4.0, 2316.0), occluding: true };
        assert_eq!(
            FoldLayout::choose((904.0, 2316.0), 2.625, compact_book),
            FoldLayout::SingleScreen
        );

        // Compact height stays SingleScreen even with a horizontal hinge.
        let compact_tabletop =
            Posture::Tabletop { hinge: Rect::new(0.0, 450.0, 2316.0, 4.0), occluding: true };
        assert_eq!(
            FoldLayout::choose((2316.0, 904.0), 2.625, compact_tabletop),
            FoldLayout::SingleScreen
        );

        // Flat unfolded stays SingleScreen.
        assert_eq!(
            FoldLayout::choose((1812.0, 2176.0), 2.625, Posture::Flat),
            FoldLayout::SingleScreen
        );

        // Occluding book hinge leaves the hinge band untouched.
        let book = Posture::Book { hinge: Rect::new(890.0, 0.0, 32.0, 2176.0), occluding: true };
        assert_eq!(
            FoldLayout::choose((1812.0, 2176.0), 2.625, book),
            FoldLayout::BookSplit {
                left: Rect::new(0.0, 0.0, 890.0, 2176.0),
                right: Rect::new(922.0, 0.0, 890.0, 2176.0),
            }
        );

        // Non-occluding crease splits cleanly along its center.
        let crease = Posture::Book { hinge: Rect::new(900.0, 0.0, 12.0, 2176.0), occluding: false };
        assert_eq!(
            FoldLayout::choose((1812.0, 2176.0), 2.625, crease),
            FoldLayout::BookSplit {
                left: Rect::new(0.0, 0.0, 906.0, 2176.0),
                right: Rect::new(906.0, 0.0, 906.0, 2176.0),
            }
        );

        // Occluding tabletop hinge leaves the hinge band untouched.
        let tabletop =
            Posture::Tabletop { hinge: Rect::new(0.0, 1072.0, 2176.0, 32.0), occluding: true };
        assert_eq!(
            FoldLayout::choose((2176.0, 1812.0), 2.625, tabletop),
            FoldLayout::TabletopSplit {
                top: Rect::new(0.0, 0.0, 2176.0, 1072.0),
                bottom: Rect::new(0.0, 1104.0, 2176.0, 708.0),
            }
        );

        // Asymmetric hinge leaving an unusable sliver falls back to SingleScreen.
        let sliver = Posture::Book { hinge: Rect::new(100.0, 0.0, 20.0, 2176.0), occluding: true };
        assert_eq!(FoldLayout::choose((1812.0, 2176.0), 2.625, sliver), FoldLayout::SingleScreen);
    }

    #[test]
    fn runtime_resize_preserves_state_across_fold_and_unfold() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        let games: Vec<Game> = (0..6)
            .map(|i| Game {
                id: format!("gba-game-{i}"),
                title: format!("Game {i}"),
                system: "gba".into(),
                ..Game::default()
            })
            .collect();
        app.set_games(games, 1.0);
        app.library = LibraryState::Ready;

        app.set_density(2.625);
        app.stand_alone(Some((904.0, 2316.0)));
        assert!(app.is_alone());
        assert_eq!(app.fold_layout(), Some(FoldLayout::SingleScreen));

        app.view = View::Tab(Tab::Collection);
        app.selected = 3;
        assert_eq!(app.games[app.shown[app.selected]].id, "gba-game-3");

        app.stand_alone(Some((1812.0, 2176.0)));
        assert_eq!(app.view, View::Tab(Tab::Collection));
        assert_eq!(app.selected, 3);
        assert_eq!(app.games[app.shown[app.selected]].id, "gba-game-3");

        app.panel = Panel::About;
        app.stand_alone(Some((904.0, 2316.0)));
        assert_eq!(app.fold_layout(), Some(FoldLayout::SingleScreen));
        assert_eq!(app.panel, Panel::About);
        assert_eq!(app.selected, 3);
    }

    #[test]
    fn thor_two_display_mode_stays_unaffected() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.stand_alone(None);
        app.resize(Screen::Upper, 1920.0, 1080.0);
        app.resize(Screen::Lower, 1240.0, 1080.0);
        app.set_hinge(Some(Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: true,
            bounds: Rect::new(900.0, 0.0, 20.0, 1080.0),
        }));
        assert!(!app.is_alone());
        assert_eq!(app.fold_layout(), None);
        assert_eq!(app.size(Screen::Upper), (1920.0, 1080.0));
        assert_eq!(app.size(Screen::Lower), (1240.0, 1080.0));
    }

    #[test]
    fn book_split_halves_respect_hinge_bounds_and_swap_screens() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_density(2.625);
        app.stand_alone(Some((1812.0, 2176.0)));
        app.set_hinge(Some(Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: true,
            bounds: Rect::new(890.0, 0.0, 32.0, 2176.0),
        }));
        assert!(app.is_alone(), "split is still the single-window mode");
        assert!(app.is_split());
        assert!(
            !app.is_overlay(),
            "book split uses dual-screen rendering, not single-screen overlay"
        );
        let halves = app.halves(1.0).expect("split halves");
        assert_eq!(halves[0], Rect::new(0.0, 0.0, 890.0, 2176.0));
        assert_eq!(halves[1], Rect::new(922.0, 0.0, 890.0, 2176.0));
        assert_eq!(app.size(Screen::Upper), (890.0, 2176.0));
        assert_eq!(app.size(Screen::Lower), (890.0, 2176.0));

        // Honoring prefs.swap_screens puts Upper on the right and Lower on the left.
        app.prefs.swap_screens = true;
        app.arrange_halves(1.0);
        let swapped = app.halves(1.0).expect("swapped split halves");
        assert_eq!(swapped[0], Rect::new(922.0, 0.0, 890.0, 2176.0));
        assert_eq!(swapped[1], Rect::new(0.0, 0.0, 890.0, 2176.0));
    }

    #[test]
    fn tabletop_split_halves_respect_hinge_bounds() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_density(2.625);
        app.stand_alone(Some((2176.0, 1812.0)));
        app.set_hinge(Some(Hinge {
            orientation: FoldOrientation::Horizontal,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: true,
            bounds: Rect::new(0.0, 890.0, 2176.0, 32.0),
        }));
        assert!(app.is_alone(), "split is still the single-window mode");
        assert!(app.is_split());
        assert!(!app.is_overlay());
        let halves = app.halves(1.0).expect("tabletop halves");
        assert_eq!(halves[0], Rect::new(0.0, 0.0, 2176.0, 890.0));
        assert_eq!(halves[1], Rect::new(0.0, 922.0, 2176.0, 890.0));
        assert_eq!(app.size(Screen::Upper), (2176.0, 890.0));
        assert_eq!(app.size(Screen::Lower), (2176.0, 890.0));
    }

    #[test]
    fn flat_posture_falls_back_to_single_window_layout() {
        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_density(2.625);
        app.stand_alone(Some((1812.0, 2176.0)));
        app.set_hinge(Some(Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: true,
            bounds: Rect::new(890.0, 0.0, 32.0, 2176.0),
        }));
        assert!(app.is_alone());
        assert!(app.is_split());
        assert!(!app.is_overlay());

        app.set_hinge(Some(Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::Flat,
            separating: false,
            occluding: false,
            bounds: Rect::new(906.0, 0.0, 0.0, 2176.0),
        }));
        assert!(app.is_alone());
        assert!(!app.is_split());
        assert!(app.is_overlay());
        assert_eq!(app.fold_layout(), Some(FoldLayout::SingleScreen));
        let halves = app.halves(1.0).expect("single-window halves");
        assert_eq!(halves[0], Rect::new(0.0, 0.0, 1812.0, 2176.0));
    }

    #[test]
    fn touch_alone_in_split_routes_to_correct_screen_and_ignores_hinge_gap() {
        use crate::app::Touch;

        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.library = LibraryState::Ready;
        app.set_density(2.625);
        app.stand_alone(Some((1812.0, 2176.0)));
        app.set_hinge(Some(Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: true,
            bounds: Rect::new(890.0, 0.0, 32.0, 2176.0),
        }));
        app.view = View::Tab(Tab::Settings);
        app.settings_tab = 0;

        // Touch inside the occluding hinge gap [890..922] is ignored.
        let rev_before = app.revision();
        app.touch_alone(Touch::Down, 906.0, 500.0, 2.0);
        app.touch_alone(Touch::Up, 906.0, 500.0, 2.05);
        assert_eq!(app.revision(), rev_before);
        assert_eq!(app.settings_tab, 0);

        // Touch on settings group 1 in the Lower (right) half switches settings_tab to 1.
        let group = crate::layout::group(&app, 1);
        let (gx, gy) = group.center();
        app.touch_alone(Touch::Down, 922.0 + gx, gy, 3.0);
        app.touch_alone(Touch::Up, 922.0 + gx, gy, 3.05);
        assert_eq!(app.settings_tab, 1);

        // Same coordinates on the Upper (left) half do not hit Lower's settings group bar.
        app.settings_tab = 0;
        app.touch_alone(Touch::Down, gx, gy, 4.0);
        app.touch_alone(Touch::Up, gx, gy, 4.05);
        assert_eq!(app.settings_tab, 0);
    }

    #[test]
    fn one_resize_event_triggers_one_stand_alone() {
        let mut a = App::new(Prefs::default(), Fonts::new(None));
        let mut b = App::new(Prefs::default(), Fonts::new(None));
        a.set_density(2.625);
        b.set_density(2.625);
        a.stand_alone(Some((904.0, 2316.0)));
        b.stand_alone(Some((904.0, 2316.0)));
        let rev_a0 = a.revision();
        let rev_b0 = b.revision();

        // ScreenView.onSurfaceChanged calls set_density then stand_alone; same density must not
        // cause a second stand_alone or extra revision bump compared to stand_alone alone.
        a.set_density(2.625);
        a.stand_alone(Some((1812.0, 2176.0)));
        b.stand_alone(Some((1812.0, 2176.0)));
        assert_eq!(a.revision() - rev_a0, b.revision() - rev_b0);
        assert!(a.revision() > rev_a0);

        // Duplicate resize with the same size is a no-op.
        let rev_after = a.revision();
        a.stand_alone(Some((1812.0, 2176.0)));
        assert_eq!(a.revision(), rev_after);
    }

    #[test]
    fn split_keeps_alone_meaning_and_changes_only_overlay_behavior() {
        use crate::app::Row;

        let mut app = App::new(Prefs::default(), Fonts::new(None));
        app.set_density(2.625);
        app.stand_alone(Some((1812.0, 2176.0)));
        assert!(app.is_alone());
        assert!(app.is_overlay());
        assert!(!app.can_focus_upper());
        assert!(app.fitting(vec![Row::Swap]).is_empty());

        app.set_hinge(Some(Hinge {
            orientation: FoldOrientation::Vertical,
            state: FoldState::HalfOpened,
            separating: true,
            occluding: true,
            bounds: Rect::new(890.0, 0.0, 32.0, 2176.0),
        }));
        // is_alone still means the single window, including a hinge split.
        assert!(app.is_alone());
        assert!(app.is_split());
        // The halves are separate screens, so overlay-only behavior does not apply.
        assert!(!app.is_overlay());
        assert!(!app.can_focus_upper());
        assert_eq!(app.fitting(vec![Row::Swap]), vec![Row::Swap]);
        assert!(!app.upside_down());
        app.prefs.swap_screens = true;
        assert!(
            !app.upside_down(),
            "swap in a split moves the halves, it does not turn the upper screen"
        );

        app.stand_alone(None);
        assert!(!app.is_alone());
        assert!(!app.is_split());
        assert!(!app.is_overlay());
    }
}
