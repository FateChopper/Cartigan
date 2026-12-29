//! An even clock for the frames of one screen.
//!
//! A frame starts whenever the drawing thread gets to it, a little early or late every time. Motion
//! that follows that time trembles, even if the screen misses nothing. So the frames get times that
//! are whole refreshes apart, and those times stay close to the real one.

use std::time::Duration;

const KEPT: usize = 24;
/// Reset the motion clock across a gap this long, even if it was a stall.
const PAUSE: f64 = 0.1;
/// Up to here it can still be a very slow frame, if nobody asked for the gap.
const STALL: f64 = 3.0;

/// Full-size picture submissions on one physical screen. A late interval can have
/// many causes. Only intervals that were meant to take one refresh count here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PictureStats {
    pub peak: Duration,
    pub samples: u32,
    pub late: u32,
}

pub struct Pace {
    pictures: PictureStats,
    run: Option<u64>,
    /// Whether the frame that just went to the driver included a picture.
    submitted: bool,
    /// Seconds per refresh, as far as known.
    period: f64,
    gaps: [f64; KEPT],
    count: usize,
    real: f64,
    shown: f64,
    /// Frames and missed refreshes since `since`.
    frames: u32,
    missed: u32,
    since: f64,
    rate: (u32, u32),
    /// The same since the start, with every long gap that wasn't meant as one.
    total: (u32, u32),
}

impl Pace {
    /// `hertz` is what the screen claims. An overclocked one is measured.
    pub fn new(hertz: f64) -> Self {
        let hertz = if (24.0..=500.0).contains(&hertz) { hertz } else { 60.0 };
        Self {
            pictures: PictureStats::default(),
            run: None,
            submitted: false,
            period: 1.0 / hertz,
            gaps: [0.0; KEPT],
            count: 0,
            real: f64::NEG_INFINITY,
            shown: f64::NEG_INFINITY,
            frames: 0,
            missed: 0,
            since: 0.0,
            rate: (0, 0),
            total: (0, 0),
        }
    }

    /// Call once per physical frame, after drawing both halves of a shared window.
    pub fn submitted_pictures(&mut self, elapsed: Duration) {
        self.submitted = !elapsed.is_zero();
        self.pictures.peak = self.pictures.peak.max(elapsed);
    }

    /// Counters belong to a single run of Show frame rate on this surface.
    pub(crate) fn picture_stats(&mut self, run: Option<u64>) -> Option<PictureStats> {
        // One screen might have slept through a quick off/on cycle.
        if self.run != run {
            self.run = run;
            self.submitted = false;
            self.pictures = PictureStats::default();
        }
        run.map(|_| self.pictures)
    }

    /// How often the screen can show a new picture in a second.
    pub fn hertz(&self) -> f64 {
        1.0 / self.period
    }

    /// The time that a frame should show, if its drawing starts at `now`. Never before `now`.
    /// `waited` says that it was due later than the refresh after the last one, so what was left out
    /// in between wasn't missed.
    pub fn frame(&mut self, now: f64, waited: bool) -> f64 {
        let gap = now - self.real;
        self.real = now;
        self.total.0 = self.total.0.wrapping_add(1);
        // The gap ending now belongs to the previous draw, never the one about to start.
        let picture = std::mem::take(&mut self.submitted);
        let continuous = (0.0..PAUSE).contains(&gap);
        if continuous || (!waited && (0.0..STALL).contains(&gap)) {
            // Classify the gap once, before the period can be recalibrated.
            // An unplanned stall resets motion but still belongs in the overlay.
            self.frames += 1;
            if !waited {
                let late = ((gap / self.period).round() as u32).saturating_sub(1);
                self.total.1 = self.total.1.wrapping_add(late);
                self.missed += late;
                if picture {
                    self.pictures.samples = self.pictures.samples.saturating_add(1);
                    self.pictures.late = self.pictures.late.saturating_add(late.min(1));
                }
            }
            if now - self.since >= 1.0 {
                let rate = f64::from(self.frames) / (now - self.since);
                self.rate = (rate.round() as u32, self.missed);
                (self.frames, self.missed, self.since) = (0, 0, now);
            }
        } else {
            (self.frames, self.missed, self.since) = (0, 0, now);
        }
        if !continuous {
            self.count = 0;
            self.shown = now;
            return now;
        }
        // One that waited took several refreshes on purpose.
        let taken = if waited { (gap / self.period).round().max(1.0) } else { 1.0 };
        self.gaps[self.count % KEPT] = gap / taken;
        self.count += 1;
        if self.count >= KEPT && self.count % KEPT == 0 {
            let mut sorted = self.gaps;
            sorted.sort_by(f64::total_cmp);
            // Most frames take one refresh. A screen that only sometimes keeps up still shows its
            // period in the quick half.
            let typical = sorted[KEPT / 3];
            if (1.0 / 500.0..1.0 / 24.0).contains(&typical) {
                // A little off is noise, and a lot is another rate.
                let same = (typical / self.period - 1.0).abs() < 0.25;
                self.period += (typical - self.period) * if same { 0.5 } else { 1.0 };
            }
        }
        // The next refresh is when this frame shows.
        let ideal = now + self.period;
        let steps = ((ideal - self.shown) / self.period).round().max(1.0);
        let even = self.shown + steps * self.period;
        self.shown = (even + (ideal - even) * 0.06).clamp(now, now + 2.0 * self.period);
        self.shown
    }

    /// Frames in the last full second of motion, and refreshes without a new one.
    pub fn rate(&self) -> (u32, u32) {
        self.rate
    }

    /// All frames so far, and all refreshes that should have had one and didn't.
    pub fn total(&self) -> (u32, u32) {
        self.total
    }
}

/// Milliseconds that something took, typically and at worst, over the last second.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Cost {
    pub typical: f32,
    pub worst: f32,
}

/// Adds up what every frame takes.
#[derive(Debug, Default)]
pub struct Meter {
    sum: f32,
    worst: f32,
    count: u32,
    since: f64,
    cost: Option<Cost>,
}

impl Meter {
    /// Another frame, at `now`, that took this many seconds.
    pub fn add(&mut self, now: f64, seconds: f32) {
        self.sum += seconds;
        self.worst = self.worst.max(seconds);
        self.count += 1;
        // The very first answer comes at once.
        if self.cost.is_none() || !(0.0..1.0).contains(&(now - self.since)) {
            let typical = 1000.0 * self.sum / self.count as f32;
            self.cost = Some(Cost { typical, worst: 1000.0 * self.worst });
            (self.sum, self.worst, self.count, self.since) = (0.0, 0.0, 0, now);
        }
    }

    pub fn cost(&self) -> Option<Cost> {
        self.cost
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picture_intervals_follow_the_upload_and_exclude_waits() {
        let mut pace = Pace::new(120.0);
        let run = Some(1);
        pace.picture_stats(run);
        pace.frame(0.0, false);
        pace.frame(0.04, false); // A late frame before the first upload counts for nothing.
        pace.submitted_pictures(Duration::from_millis(2));
        pace.frame(0.048, false);
        pace.submitted_pictures(Duration::from_millis(5));
        pace.frame(0.08, false); // Several missed refreshes, one late interval.
        pace.frame(0.12, false); // No upload in the previous frame.
        pace.submitted_pictures(Duration::from_millis(1));
        pace.frame(0.4, true);
        pace.submitted_pictures(Duration::from_millis(1));
        pace.frame(6.0, false);
        pace.frame(6.02, false);
        assert_eq!(
            pace.picture_stats(run),
            Some(PictureStats { peak: Duration::from_millis(5), samples: 2, late: 1 })
        );
    }

    #[test]
    fn a_new_measurement_cannot_inherit_an_old_upload() {
        let mut pace = Pace::new(120.0);
        pace.picture_stats(Some(1));
        pace.frame(1.0, false);
        pace.submitted_pictures(Duration::from_millis(10));
        pace.frame(1.1, false);
        assert_eq!(pace.picture_stats(Some(3)), Some(PictureStats::default()));
        pace.submitted_pictures(Duration::from_millis(2));
        assert_eq!(pace.picture_stats(None), None);
        pace.frame(1.2, false);
        assert_eq!(pace.picture_stats(Some(5)), Some(PictureStats::default()));
    }

    #[test]
    fn a_meter_tells_the_typical_and_the_worst_of_a_second() {
        let mut meter = Meter::default();
        assert_eq!(meter.cost(), None);
        meter.add(5.0, 0.004);
        for i in 1..=100 {
            meter.add(5.0 + f64::from(i) / 100.0, if i == 50 { 0.012 } else { 0.002 });
        }
        let cost = meter.cost().expect("a second is over");
        assert!((cost.typical - 2.1).abs() < 0.01 && (cost.worst - 12.0).abs() < 0.01, "{cost:?}");
    }

    /// Draws at `hertz` with starts that are up to 2 ms off, and returns the times it got.
    fn run(claimed: f64, hertz: f64, frames: usize) -> (Pace, Vec<f64>) {
        let mut pace = Pace::new(claimed);
        let times = (0..frames)
            .map(|i| {
                let late = (i * 7919 % 13) as f64 / 13.0 * 0.002;
                let now = 100.0 + i as f64 / hertz + late;
                let shown = pace.frame(now, false);
                assert!(shown >= now && shown <= now + 0.04);
                shown
            })
            .collect();
        (pace, times)
    }

    #[test]
    fn uneven_starts_become_even_frames() {
        let (pace, times) = run(120.0, 120.0, 600);
        for pair in times[60..].windows(2) {
            assert!((pair[1] - pair[0] - 1.0 / 120.0).abs() < 0.0004, "{}", pair[1] - pair[0]);
        }
        assert_eq!(pace.rate(), (120, 0));
    }

    #[test]
    fn a_long_stall_counts_but_a_wanted_pause_does_not() {
        let mut pace = Pace::new(100.0);
        pace.frame(1.0, false);
        pace.frame(1.01, false);
        pace.frame(1.21, false);
        assert_eq!(pace.total(), (3, 19));
        pace.frame(2.21, true);
        assert_eq!(pace.total(), (4, 19));
    }

    #[test]
    fn a_stall_stays_visible_in_the_live_rate_on_each_screen() {
        for (hz, frames, missed) in [(120, 97, 23), (60, 49, 11)] {
            let mut pace = Pace::new(f64::from(hz));
            for i in 0..=hz * 4 / 5 {
                pace.frame(f64::from(i) / f64::from(hz), false);
            }
            // No request to wait. The final frame took 200 ms.
            assert_eq!(pace.frame(1., false), 1.);
            assert_eq!(pace.rate(), (frames, missed));
            assert_eq!(pace.total(), (frames + 1, missed));
            for i in 1..=hz {
                pace.frame(1. + f64::from(i) / f64::from(hz), false);
            }
            assert_eq!(pace.rate(), (hz, 0));
        }
    }

    #[test]
    fn deliberate_waits_and_sleep_do_not_pollute_the_next_window() {
        for (resume, waited) in [(0.25, true), (STALL, false)] {
            let mut pace = Pace::new(120.);
            pace.frame(0., false);
            pace.frame(resume, waited);
            for i in 1..=120 {
                pace.frame(resume + f64::from(i) / 120., false);
            }
            assert_eq!(pace.rate(), (120, 0));
            assert_eq!(pace.total().1, 0);
        }
    }

    #[test]
    fn a_rate_change_counts_the_boundary_gap_only_at_the_previous_period() {
        let mut pace = Pace::new(120.);
        for i in 0..=60 {
            pace.frame(f64::from(i) / 60., false);
        }
        assert_eq!(pace.total().1, KEPT as u32);
        assert_eq!(pace.rate(), (60, pace.total().1));
    }

    #[test]
    fn an_overclocked_screen_is_measured() {
        let (pace, times) = run(60.0, 120.0, 900);
        assert!((pace.period - 1.0 / 120.0).abs() < 0.0004, "{}", pace.period);
        for pair in times[600..].windows(2) {
            assert!((pair[1] - pair[0] - 1.0 / 120.0).abs() < 0.0008);
        }
    }

    #[test]
    fn a_pause_starts_over() {
        let mut pace = Pace::new(120.0);
        pace.frame(1.0, false);
        pace.frame(1.01, false);
        assert_eq!(pace.frame(9.0, false), 9.0);
    }

    #[test]
    fn every_other_refresh_is_no_slower_screen() {
        let (mut pace, times) = run(120.0, 120.0, 240);
        let start = 100.0 + 240.0 / 120.0;
        let mut last = times[239];
        for i in 0..240 {
            let shown = pace.frame(start + f64::from(i) / 60.0, true);
            assert!(i < 60 || (shown - last - 1.0 / 60.0).abs() < 0.0004, "{}", shown - last);
            last = shown;
        }
        assert!((pace.hertz() - 120.0).abs() < 1.0);
        assert_eq!(pace.rate(), (60, 0));
    }
}
