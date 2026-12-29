//! Writes every sound and track as a WAV file, to listen to them and measure them.
//!
//! `cargo run --release -p cartigan-ui --example listen -- FOLDER [sounds | NUMBER OF A TRACK]`

use std::io::Write;
use std::path::Path;

use cartigan_ui::audio::{Manner, SAMPLE_RATE, Sound, render};
use cartigan_ui::music::{PLACES, Player, TRACKS, Tune, duration};

fn wav(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let size = 4 * samples.len() as u32;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + size).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    // Floats, two channels.
    file.write_all(&[3, 0, 2, 0])?;
    file.write_all(&SAMPLE_RATE.to_le_bytes())?;
    file.write_all(&(8 * SAMPLE_RATE).to_le_bytes())?;
    file.write_all(&[8, 0, 32, 0])?;
    file.write_all(b"data")?;
    file.write_all(&size.to_le_bytes())?;
    samples.iter().try_for_each(|sample| file.write_all(&sample.to_le_bytes()))
}

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "target/listen".into());
    let folder = Path::new(&folder);
    let only = std::env::args().nth(2);
    std::fs::create_dir_all(folder)?;
    let start = std::time::Instant::now();
    for sound in Sound::ALL {
        for (clicks, set) in [(false, "chime"), (true, "click")] {
            let name = format!("{set}-{sound:?}.wav").to_lowercase();
            wav(&folder.join(name), &render(sound, Manner { clicks, ..Manner::default() }))?;
        }
    }
    println!("{} sounds in {:?}", 2 * Sound::ALL.len(), start.elapsed());
    for (track, name) in TRACKS.iter().chain(&PLACES).enumerate() {
        if only.as_ref().is_some_and(|only| *only != track.to_string()) {
            continue;
        }
        let seconds = duration(track);
        let mut player = Player::default();
        player.set(Some(Tune { track, at: 0.0, volume: 1.0 }), false);
        let mut samples = vec![0.0; (seconds * f64::from(SAMPLE_RATE)) as usize * 2];
        let start = std::time::Instant::now();
        samples.chunks_mut(2048).for_each(|block| {
            player.fill(block);
        });
        let share = 100.0 * start.elapsed().as_secs_f64() / seconds;
        println!("{name}: {seconds:.0} s, {share:.2}% of one core");
        wav(&folder.join(format!("track-{track}.wav")), &samples)?;
    }
    Ok(())
}
