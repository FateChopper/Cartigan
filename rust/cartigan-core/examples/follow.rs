//! Follows a game in a RetroArch on this computer and prints what it says, for checks by hand.
//! `cargo run --example follow -- system "name of the file" seconds`

use std::time::{Duration, Instant};

use cartigan_core::live::{AREAS, Heard, Known, Link, PORT, Wish};

fn main() -> std::io::Result<()> {
    let system = std::env::args().nth(1).unwrap_or_default();
    let file = std::env::args().nth(2).unwrap_or_default();
    let Some(game) = Known::of(&system, [file.as_str()]) else {
        println!("{file} for {system} isn't a game that can be followed.");
        return Ok(());
    };
    let seconds = std::env::args().nth(3).and_then(|text| text.parse().ok()).unwrap_or(5.0);
    let mut link = Link::open(Wish { game, file }, PORT)?;
    let start = Instant::now();
    while start.elapsed().as_secs_f64() < seconds {
        let asked = Instant::now();
        let heard = link.look();
        let took = asked.elapsed().as_secs_f64() * 1000.0;
        let time = start.elapsed().as_secs_f64();
        match heard {
            Heard::Live(look) => {
                let been = (0..32).flat_map(|y| (0..64).map(move |x| (x, y)));
                println!(
                    "{time:5.2} s, {took:4.1} ms: {} at {:.2}, {:.2}, energy {} of {}, missiles {} of {}, {} squares",
                    AREAS[usize::from(look.area)],
                    look.at.0,
                    look.at.1,
                    look.energy.now,
                    look.energy.most,
                    look.missiles.now,
                    look.missiles.most,
                    been.filter(|(x, y)| look.seen(*x, *y)).count(),
                );
            }
            other => println!("{time:5.2} s, {took:4.1} ms: {other:?}"),
        }
        std::thread::sleep(Duration::from_secs_f64(link.wait()));
    }
    Ok(())
}
