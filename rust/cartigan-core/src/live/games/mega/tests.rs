//! One for each game. All numbers in them are made up.

use super::super::super::sheet::Shape;
use super::super::super::{Gauge, Mate, Page};
use super::super::tests::page;

type Puts<'a> = &'a [(u32, Vec<u8>)];

fn genesis(name: &str, puts: Puts) -> Option<Page> {
    page("Genesis", name, puts)
}

/// The page with one more thing in the memory.
fn but(name: &str, puts: Puts, more: (u32, Vec<u8>)) -> Option<Page> {
    genesis(name, &[puts, &[more]].concat())
}

fn gauge(page: &Page, name: &str) -> (u32, u32) {
    let found = page.gauges.iter().find(|gauge| gauge.name == name);
    let found = found.unwrap_or_else(|| panic!("no {name} in {page:?}"));
    (found.now, found.most)
}

fn team(page: &Page) -> Vec<(&str, u16, u16, u16)> {
    let mut found = Vec::new();
    for Mate { name, level, health } in &page.team {
        found.push((name.as_str(), *level, health.now, health.most));
    }
    found
}

fn done(page: &Page) -> Vec<&'static str> {
    page.goals.iter().filter(|goal| goal.done).map(|goal| goal.name).collect()
}

/// Rings, time and score as all Sonic games have them.
fn counters(rings: u32, count: u8, minutes: u8, seconds: u8, score: u16) -> (u32, Vec<u8>) {
    let [high, low] = score.to_be_bytes();
    (rings, vec![0, count, 0, minutes, seconds, 30, 0, 0, high, low])
}

#[test]
fn sonic_runs_through_an_act() {
    let puts = [
        (0xff_f600, vec![0x0c]),
        (0xff_fe10, vec![2, 1, 4]),
        counters(0xff_fe20, 57, 2, 41, 1230),
        (0xff_fe57, vec![3]),
    ];
    let name = "Sonic The Hedgehog (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Marble Zone, Act 2");
    assert_eq!((gauge(&page, "Rings"), gauge(&page, "Lives")), ((57, 0), (4, 0)));
    assert_eq!((gauge(&page, "Time"), gauge(&page, "Score")), ((161, 0), (12_300, 0)));
    assert_eq!(gauge(&page, "Emeralds"), (3, 6));
    assert!(!page.paused);
    assert!(but(name, &puts, (0xff_f63a, vec![0, 1])).unwrap().paused);
    let last = but(name, &puts, (0xff_fe10, vec![5, 2])).unwrap();
    assert_eq!(last.place, "Final Zone");
    let special = but(name, &puts, (0xff_f600, vec![0x10])).unwrap();
    assert_eq!(special.place, "Special Stage");
    assert!(special.gauges.iter().all(|gauge| gauge.name != "Rings"));
    // The title, and a demo.
    assert_eq!(but(name, &puts, (0xff_f600, vec![4])), None);
    assert_eq!(but(name, &puts, (0xff_fff0, vec![0, 1])), None);
}

#[test]
fn sonic_2_leaves_out_races() {
    let puts = [
        (0xff_f600, vec![0x8c]),
        (0xff_fe10, vec![0x0d, 1, 3]),
        counters(0xff_fe20, 9, 0, 20, 50),
        (0xff_ffb1, vec![7]),
    ];
    let name = "Sonic The Hedgehog 2 (World) (Rev A)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Chemical Plant Zone, Act 2");
    assert_eq!((gauge(&page, "Score"), gauge(&page, "Emeralds")), ((500, 0), (7, 7)));
    let third = but(name, &puts, (0xff_fe10, vec![5, 0])).unwrap();
    assert_eq!(third.place, "Metropolis Zone, Act 3");
    assert_eq!(but(name, &puts, (0xff_ffd8, vec![0, 1])), None);
    assert_eq!(but(name, &puts, (0xff_fe10, vec![3, 0])), None);
}

#[test]
fn sonic_3_and_the_next_one_differ_in_what_marks_a_demo() {
    let puts = [
        (0xff_f600, vec![0x0c]),
        (0xff_ee4e, vec![5, 0]),
        (0xff_fe10, vec![5, 1, 8]),
        counters(0xff_fe20, 100, 5, 5, 777),
        (0xff_ffb0, vec![2, 0]),
    ];
    let (alone, both) =
        ("Sonic The Hedgehog 3 (USA)", "Sonic & Knuckles + Sonic The Hedgehog 3 (World)");
    for name in [alone, both, "Sonic & Knuckles (World)", "Sonic 3 & Knuckles"] {
        let page = genesis(name, &puts).unwrap();
        assert_eq!(page.place, "Icecap Zone, Act 1", "{name}");
        assert_eq!((gauge(&page, "Rings"), gauge(&page, "Emeralds")), ((100, 0), (2, 7)));
    }
    assert_eq!(but(alone, &puts, (0xff_fff0, vec![0, 1])), None);
    assert_eq!(but(both, &puts, (0xff_ffd0, vec![0, 1])), None);
    let great = but(both, &puts, (0xff_ffb0, vec![7, 3])).unwrap();
    assert_eq!(gauge(&great, "Super Emeralds"), (3, 7));
    let more = [(0xff_f600, vec![0x34]), (0xff_e438, vec![0, 44])];
    let special = genesis(both, &[&puts[..], &more].concat()).unwrap();
    assert_eq!(special.gauges[0], Gauge::count("Blue Spheres", 44u8));
}

#[test]
fn sonic_cd_tells_the_time_of_the_level() {
    let puts = [
        (0xff_0f20, vec![0b101]),
        (0xff_1506, vec![4, 0, 6]),
        counters(0xff_1512, 12, 1, 1, 300),
        (0xff_152e, vec![0x81]),
        (0xff_d080, vec![0x1c]),
        (0xff_d0c0, vec![0x1c]),
        (0xff_d140, vec![0x1c]),
    ];
    let page_with = |more: Puts| page("Sega CD", "Sonic CD (USA)", &[&puts[..], more].concat());
    let page = page_with(&[]).unwrap();
    assert_eq!(page.place, "Wacky Workbench Zone 1, Present");
    assert_eq!((gauge(&page, "Lives"), gauge(&page, "Time")), ((6, 0), (61, 0)));
    assert_eq!((gauge(&page, "Score"), gauge(&page, "Time Stones")), ((3000, 0), (2, 7)));
    let race = page_with(&[(0xff_0f01, vec![1])]).unwrap();
    assert!(race.gauges.iter().all(|gauge| gauge.name != "Lives"));
    // Out of the level nothing draws the numbers.
    assert_eq!(page_with(&[(0xff_d080, vec![0])]), None);
    assert_eq!(page_with(&[(0xff_1580, vec![0, 1])]), None);
}

#[test]
fn phantasy_star_2_reads_its_own_letters() {
    let puts = [
        (0xff_f600, vec![0x0c]),
        (0xff_c600, vec![0, 1]),
        (0xff_c608, vec![0, 1, 0, 0]),
        // Of the one with the number 0, and then of the next one.
        (0xff_c002, vec![0, 40, 0, 55]),
        (0xff_c00a, vec![0, 7]),
        (0xff_c042, vec![0, 0, 0, 90]),
        (0xff_c04a, vec![0, 9]),
        (0xff_c660, vec![11, 37, 38, 0, 12, 49, 2, 0]),
        (0xff_c620, vec![0, 0, 1, 0]),
        (0xff_c640, vec![0, 0x20]),
    ];
    let name = "Phantasy Star II (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Roron");
    assert_eq!(team(&page), [("Bm1", 9, 0, 90), ("Aab", 7, 40, 55)]);
    assert_eq!(gauge(&page, "Meseta"), (256, 0));
    let away = [(0xff_c640, vec![0, 0]), (0xff_c658, vec![0, 1])];
    assert_eq!(genesis(name, &[&puts[..], &away].concat()).unwrap().place, "Dezolis");
    assert_eq!(but(name, &puts, (0xff_f600, vec![4])), None);
}

#[test]
fn phantasy_star_3_goes_through_its_list() {
    let puts = [
        (0xff_d012, vec![0, 0x10]),
        (0xff_d026, vec![0, 1]),
        (0xff_d050, vec![1, 0, 0, 0x80]),
        (0xff_d022, vec![0, 0x5a]),
        (0xff_c040, vec![0, 0, 2, 0]),
        (0xff_c0a7, b"Abel\xfc".to_vec()),
        (0xff_c0ad, vec![12, 0, 60]),
        (0xff_c0b2, vec![0, 31]),
        (0xff_c127, b"Bertha".to_vec()),
        (0xff_c12d, vec![3, 0, 44]),
        (0xff_c132, vec![0, 44]),
    ];
    let name = "Phantasy Star III - Generations of Doom (USA, Europe, Korea)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Landen");
    assert_eq!(team(&page), [("Bertha", 3, 44, 44), ("Abel", 12, 31, 60)]);
    assert_eq!(gauge(&page, "Meseta"), (512, 0));
    assert_eq!(but(name, &puts, (0xff_d012, vec![0, 4])), None);
}

#[test]
fn phantasy_star_4_leaves_out_free_places() {
    let puts = [
        (0xff_ef00, vec![0, 0x0c]),
        (0xff_f40a, vec![4, 0xff, 0, 0xff, 0xff]),
        (0xff_f438, vec![0, 0, 0, 77]),
        (0xff_ec28, vec![0, 0x88]),
        (0xff_f508, vec![0, 5]),
        (0xff_f50e, vec![0, 20, 0, 33]),
        (0xff_f708, vec![0, 14]),
        (0xff_f70e, vec![0, 99, 1, 0]),
    ];
    let name = "Phantasy Star IV (USA)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Zio's Fort");
    assert_eq!(team(&page), [("Gryz", 14, 99, 256), ("Chaz", 5, 20, 33)]);
    assert_eq!(gauge(&page, "Meseta"), (77, 0));
    assert_eq!(but(name, &puts, (0xff_ef00, vec![0, 4])), None);
}

#[test]
fn shining_force_shows_who_fights() {
    let puts = [
        (0xff_9c00, vec![1]),
        (0xff_9c8a, vec![0, 0, 0, 0b111, 0, 0, 1, 44]),
        (0xff_9c92, b"Zed       ".to_vec()),
        (0xff_9c9d, vec![4]),
        (0xff_9ca4, vec![0, 15, 0, 9]),
        (0xff_9ce2, b"Ann\0".to_vec()),
        (0xff_9ced, vec![6]),
        (0xff_9cf4, vec![0, 21, 0, 21]),
        (0xff_a18a, vec![0, 2, 0xff]),
    ];
    let name = "Shining Force (USA)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(team(&page), [("Zed", 4, 9, 15), ("Ann", 6, 21, 21)]);
    assert_eq!((gauge(&page, "Gold"), gauge(&page, "Members")), ((300, 0), (3, 0)));
    assert_eq!(but(name, &puts, (0xff_a18a, vec![0xff])), None);
}

#[test]
fn shining_force_2_goes_by_its_flags() {
    let puts = [
        (0xff_f600, vec![0, 0, 0, 90]),
        // The first, the second and the ninth joined, and all but the second fight.
        (0xff_f686, vec![0xc0, 0x80, 0, 0, 0x80, 0x80]),
        (0xff_f711, vec![8]),
        (0xff_e800, b"Uma\0".to_vec()),
        (0xff_e80b, vec![3, 0, 18, 0, 7]),
        (0xff_e9c0, b"Vic\0".to_vec()),
        (0xff_e9cb, vec![1, 0, 11, 0, 11]),
    ];
    let name = "Shining Force II (USA)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Ribble");
    assert_eq!(team(&page), [("Uma", 3, 7, 18), ("Vic", 1, 11, 11)]);
    assert_eq!((gauge(&page, "Gold"), gauge(&page, "Members")), ((90, 0), (3, 0)));
    assert_eq!(but(name, &puts, (0xff_f711, vec![200])), None);
}

#[test]
fn shining_in_the_darkness_starts_alone() {
    let puts = [(0xff_16a4, vec![0, 0, 0, 200, 0, 16]), (0xff_16b4, vec![0, 12])];
    let name = "Shining in the Darkness (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(team(&page), [("Hero", 0, 12, 16)]);
    assert_eq!(gauge(&page, "Gold"), (200, 0));
    let more = but(name, &puts, (0xff_16aa, vec![0, 10])).unwrap();
    assert_eq!(team(&more), [("Hero", 0, 12, 16), ("Milo", 0, 0, 10)]);
    assert_eq!(but(name, &puts, (0xff_16a8, vec![9, 9])), None);
}

#[test]
fn landstalker_rounds_health_up() {
    let puts = [
        (0xff_543e, vec![5, 0x20]),
        (0xff_547e, vec![7, 0]),
        (0xff_120e, vec![0, 99]),
        // Four of the first thing, the first sword, and the third one that was sold again.
        (0xff_1040, vec![0x25, 0x10]),
        (0xff_1204, vec![0, 7]),
    ];
    let name = "Landstalker (USA)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Gold")), ((6, 8), (99, 0)));
    assert_eq!(gauge(&page, "EkeEke"), (4, 9));
    assert_eq!(done(&page), ["Magic Sword"]);
    assert_eq!(but(name, &puts, (0xff_1204, vec![0, 0x8c])), None);
}

#[test]
fn beyond_oasis_counts_its_spirits() {
    let puts = [
        (0xff_10ae, vec![0, 2]),
        (0xff_1a70, vec![0, 200, 0, 1, 0, 100, 0, 50]),
        (0xff_0d7a, vec![0b101]),
    ];
    let name = "Beyond Oasis (USA)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Spirit")), ((1, 100), (50, 100)));
    assert_eq!(done(&page), ["Dytto", "Shade"]);
    assert!(genesis("Story of Thor, The (Europe)", &puts).is_some());
    assert_eq!(but(name, &puts, (0xff_1997, vec![1])), None);
}

#[test]
fn centy_is_soleil_too() {
    let puts = [(0xff_fe60, vec![0, 8, 0, 2, 0, 0, 1, 0])];
    for name in ["Crusader of Centy (USA)", "Soleil (Europe)"] {
        let page = genesis(name, &puts).unwrap();
        assert_eq!((gauge(&page, "Health"), gauge(&page, "Money")), ((25, 100), (256, 0)));
    }
    assert_eq!(genesis("Soleil (Europe)", &[(0xff_fe60, vec![0, 8, 0, 9])]), None);
}

#[test]
fn toejam_and_earl_have_a_map() {
    let puts = [
        (0xff_a248, vec![2, 0xff, 5, 0, 1, 44, 0, 0]),
        (0xff_a250, vec![1, 0, 20, 0]),
        // In the middle of the third screen from the left and the second one from the top.
        (0xff_a25a, vec![3, 0x68, 1, 0x88]),
        (0xff_a2a6, vec![4]),
        // The two screens at the left of the second line of that level.
        (0xff_91ec + 4 * 7 + 1, vec![0b1100_0000]),
        (0xff_e212, vec![1, 1, 1, 1, 0, 1, 1, 1, 0, 1]),
    ];
    let name = "ToeJam & Earl (USA, Europe, Korea)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Level 4, Dufus");
    let chart = page.chart.as_ref().unwrap();
    assert_eq!((chart.key, chart.size, chart.at), (4, (8, 7), (2.5, 1.5)));
    assert!(chart.seen(0, 1) && chart.seen(1, 1) && !chart.seen(2, 1) && !chart.seen(0, 2));
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Lives")), ((20, 27), (2, 0)));
    assert_eq!((gauge(&page, "Ship pieces"), gauge(&page, "Points")), ((2, 10), (300, 0)));
    // Nobody plays.
    assert_eq!(but(name, &puts, (0xff_a248, vec![0xff])), None);
    let end = but(name, &puts, (0xff_a2a6, vec![26])).unwrap();
    assert_eq!(end.chart, None);
}

#[test]
fn castle_of_illusion_names_its_places() {
    let puts = [
        (0xff_f300, vec![0x80, 0x0e]),
        (0xff_ff42, vec![0, 0x0a]),
        (0xff_f320, vec![0, 12, 0, 3, 0, 2]),
        (0xff_f22c, vec![0, 0, 4, 0]),
    ];
    let name = "Castle of Illusion Starring Mickey Mouse (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "The Storm");
    assert_eq!((gauge(&page, "Power"), gauge(&page, "Tries")), ((3, 5), (2, 0)));
    assert_eq!((gauge(&page, "Items"), gauge(&page, "Score")), ((12, 0), (1024, 0)));
    assert!(but(name, &puts, (0xff_f41d, vec![1])).unwrap().paused);
    assert_eq!(but(name, &puts, (0xff_f40a, vec![1])), None);
    assert_eq!(but(name, &puts, (0xff_f300, vec![0, 6])), None);
}

#[test]
fn quackshot_knows_what_donald_found() {
    let puts = [
        (0xff_ff18, vec![0, 8]),
        (0xff_8f34, vec![0, 4]),
        (0xff_8f90, vec![0, 25, 0, 40, 0, 0, 0, 6, 0, 3, 0, 2]),
        (0xff_ef34, vec![0, 0, 0, 45]),
        (0xff_eee1, vec![0xff]),
        (0xff_eee7, vec![0xff]),
    ];
    let name = "QuackShot Starring Donald Duck (World)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!((page.place.as_str(), page.paused), ("Viking Ship", true));
    assert_eq!((gauge(&page, "Power"), gauge(&page, "Lives")), ((6, 8), (3, 0)));
    assert_eq!((gauge(&page, "Popcorn"), gauge(&page, "Bubble Gum")), ((25, 0), (40, 0)));
    assert_eq!((gauge(&page, "Temper"), gauge(&page, "Score")), ((2, 5), (450, 0)));
    assert_eq!(done(&page), ["Viking Key", "Bubble Gum"]);
    assert_eq!(but(name, &puts, (0xff_ff18, vec![0, 6])), None);
}

#[test]
fn world_of_illusion_is_for_one_or_two() {
    let puts = [
        (0xff_ffd0, vec![0x80, 3]),
        (0xff_ffda, vec![0, 3]),
        (0xff_a038, vec![4]),
        (0xff_a0b8, vec![5]),
        (0xff_fd52, vec![0, 6]),
        (0xff_fcc2, vec![0, 30]),
    ];
    let name = "World of Illusion Starring Mickey Mouse and Donald Duck (USA, Korea)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Under the Sea");
    assert_eq!(page.gauges[0], Gauge::hearts(4u8, 8u8, 1));
    assert_eq!((gauge(&page, "Tries"), gauge(&page, "Cards")), ((6, 0), (30, 52)));
    let two = but(name, &puts, (0xff_ffd8, vec![0, 2])).unwrap();
    assert_eq!(gauge(&two, "Player 2"), (5, 8));
    assert_eq!(but(name, &puts, (0xff_fd5e, vec![1])), None);
}

#[test]
fn kid_chameleon_has_more_hits_with_a_helmet() {
    let puts = [
        (0xff_fbca, vec![0, 0x0c]),
        (0xff_fc1e, vec![0, 7, 0, 5, 0, 2]),
        (0xff_fc3e, vec![0, 3, 0, 4, 0, 20, 0, 0x0a, 0, 6]),
        (0xff_fc4c, vec![0, 0, 1, 1]),
    ];
    let name = "Kid Chameleon (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Windy City");
    assert_eq!((gauge(&page, "Hits"), gauge(&page, "Lives")), ((4, 5), (3, 0)));
    assert_eq!((gauge(&page, "Diamonds"), gauge(&page, "Time left")), ((20, 0), (177, 0)));
    assert_eq!(gauge(&page, "Score"), (257, 0));
    // More hits than there are without a helmet, and a demo.
    assert_eq!(but(name, &puts, (0xff_fc46, vec![0, 0])), None);
    assert_eq!(but(name, &puts, (0xff_fbc9, vec![1])), None);
}

#[test]
fn aladdin_and_the_worm_keep_letters() {
    let puts = [(0xff_7e3c, b"3".to_vec()), (0xff_efe0, b"1207".to_vec()), (0xff_effa, vec![6])];
    let page = genesis("Aladdin (USA)", &puts).unwrap();
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Lives")), ((6, 8), (3, 0)));
    assert_eq!((gauge(&page, "Apples"), gauge(&page, "Gems")), ((12, 0), (7, 0)));
    assert_eq!(but("Aladdin (USA)", &puts, (0xff_7e3c, vec![0])), None);

    let first =
        [(0xff_a6c8, b"4".to_vec()), (0xff_fbf4, b"0950".to_vec()), (0xff_fbfd, b" 85".to_vec())];
    let second =
        [(0xff_a1ea, b"2".to_vec()), (0xff_fade, b"1000".to_vec()), (0xff_fafd, b"100".to_vec())];
    let page = genesis("Earthworm Jim (USA)", &first).unwrap();
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Shots")), ((85, 0), (950, 0)));
    assert_eq!(gauge(&page, "Lives"), (4, 0));
    let page = genesis("Earthworm Jim 2 (USA)", &second).unwrap();
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Shots")), ((100, 0), (1000, 0)));
    assert_eq!(but("Earthworm Jim (USA)", &first, (0xff_fbfd, vec![1])), None);
    assert_eq!(but("Earthworm Jim 2 (USA)", &second, (0xff_a1ea, b"+".to_vec())), None);
}

#[test]
fn vectorman_counts_his_orbs() {
    let puts = [
        (0xff_c474, vec![0, 0xff, 0xdc, 0]),
        (0xff_c47e, vec![2]),
        (0xff_e864, vec![0, 0, 0x10, 0]),
        (0xff_e879, vec![4, 0, 5, 0, 3, 0, 0, 0, 2]),
        (0xff_e890, vec![1, 30]),
        (0xff_e994, vec![2]),
    ];
    let name = "Vectorman (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Day 3");
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Lives left")), ((4, 0), (2, 0)));
    assert_eq!((gauge(&page, "Time left"), gauge(&page, "Score")), ((90, 0), (4096, 0)));
    assert_eq!(gauge(&page, "Score times"), (2, 0));
    assert_eq!(but(name, &puts, (0xff_c47e, vec![0xff])), None);
}

#[test]
fn wonder_boy_has_parts_of_hearts() {
    let puts = [
        (0xff_da00, vec![2, 0x40]),
        (0xff_9f00, vec![4, 0]),
        (0xff_962c, vec![0, 0, 0, 80]),
        (0xff_9668, vec![3]),
    ];
    let name = "Wonder Boy in Monster World (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.gauges[0].shape, Shape::Hearts(256));
    assert_eq!((gauge(&page, "Hearts"), gauge(&page, "Gold")), ((576, 1024), (80, 0)));
    assert_eq!(but(name, &puts, (0xff_9f00, vec![4, 1])), None);
}

#[test]
fn flicky_looks_for_chicks() {
    let puts = [
        (0xff_ffc0, vec![0x80, 0x24]),
        (0xff_d82c, vec![0x12]),
        (0xff_d87e, vec![0, 1, 0x23, 0x40, 3, 5]),
    ];
    let name = "Flicky (USA, Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Round 12");
    assert_eq!((gauge(&page, "Chicks to find"), gauge(&page, "Lives left")), ((5, 0), (2, 0)));
    assert_eq!(gauge(&page, "Score"), (12_340, 0));
    assert_eq!(but(name, &puts, (0xff_d2a5, vec![1])), None);
    assert_eq!(but(name, &puts, (0xff_ffc0, vec![0, 4])), None);
}

#[test]
fn mean_bean_machine_lists_the_beaten() {
    let puts = [
        (0xff_e000, vec![0xf1]),
        (0xff_e00a, vec![0, 0, 3, 0xe8]),
        (0xff_0112, vec![5, 14]),
        (0xff_0117, vec![0xff, 0, 0xff]),
    ];
    let name = "Dr. Robotnik's Mean Bean Machine (USA)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!(page.place, "Stage 3, Humpty");
    assert_eq!(gauge(&page, "Score"), (1000, 0));
    assert_eq!(done(&page), ["Arms", "Frankly"]);
    assert_eq!(but(name, &puts, (0xff_0112, vec![1, 0])).unwrap().place, "Lesson 2");
    // Two people, and nobody.
    assert_eq!(but(name, &puts, (0xff_1964, vec![1])), None);
    assert_eq!(but(name, &puts, (0xff_e000, vec![0])), None);
}

#[test]
fn streets_of_rage_shows_a_share_of_its_bar() {
    let puts = [
        (0xff_ff00, vec![0, 0x16, 0, 3]),
        (0xff_ff08, vec![0, 1, 0x25, 0]),
        (0xff_ff20, vec![2, 1]),
        (0xff_b832, vec![0, 0x14]),
    ];
    let name = "Streets of Rage ~ Bare Knuckle (World)";
    let page = genesis("Streets of Rage (World)", &puts).unwrap();
    assert_eq!(page.place, "Round 4");
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Lives")), ((25, 100), (2, 0)));
    assert_eq!((gauge(&page, "Police calls"), gauge(&page, "Score")), ((1, 0), (12_500, 0)));
    assert!(genesis(name, &puts).is_some());
    assert_eq!(but("Streets of Rage", &puts, (0xff_ff2a, vec![1])), None);

    let puts = [(0xff_ef80, vec![0, 0x34]), (0xff_ef95, vec![0, 0, 0x43, 0x21])];
    let page = genesis("Streets of Rage 2 (USA)", &puts).unwrap();
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Score")), ((50, 100), (4321, 0)));
    assert_eq!(but("Streets of Rage 2 (USA)", &puts, (0xff_ef80, vec![0, 0x69])), None);
}

#[test]
fn gunstar_heroes_has_a_long_score() {
    let puts = [(0xff_a424, vec![0, 120]), (0xff_a464, vec![0, 1, 0x23, 0x45, 0x60])];
    let page = genesis("Gunstar Heroes (USA)", &puts).unwrap();
    assert_eq!((gauge(&page, "Life"), gauge(&page, "Score")), ((120, 0), (1_234_560, 0)));
    assert_eq!(but("Gunstar Heroes (USA)", &puts, (0xff_a424, vec![0, 0])), None);
}

#[test]
fn alien_soldier_is_not_american() {
    let puts = [
        (0xff_a284, vec![0, 0x10]),
        (0xff_a212, vec![0, 0, 0x55, 0, 1, 0, 2, 0]),
        (0xff_a228, vec![0, 3]),
    ];
    let name = "Alien Soldier (Europe)";
    let page = genesis(name, &puts).unwrap();
    assert_eq!((gauge(&page, "Health"), gauge(&page, "Credits")), ((50, 100), (3, 0)));
    assert_eq!(gauge(&page, "Score"), (5500, 0));
    assert_eq!(but(name, &puts, (0xff_ff5a, vec![0, 1])), None);
}
