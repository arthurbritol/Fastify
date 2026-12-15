//! Playback driver for benchmarks/playback.py.
//! Plays a file through the same `Audio` engine as the app and prints one line per
//! 250 ms on stdout: `POS <seconds> <playing|paused> <output|decode-only>`.
//! Without an audio device (CI runners) it decodes in real time without output.
use fastify::{decode, Audio, Track};
use rodio::Source;
use std::{
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

fn report(pos: Duration, state: &str, mode: &str) {
    println!("POS {:.3} {state} {mode}", pos.as_secs_f64());
    std::io::stdout().flush().unwrap();
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("uso: playback <arquivo> [segundos] [pausa]");
    let play_for = Duration::from_secs(args.next().map_or(65, |s| s.parse().unwrap()));
    let pause_for = Duration::from_secs(args.next().map_or(10, |s| s.parse().unwrap()));
    let track = Track::local(Path::new(&path)).unwrap();
    let tick = Duration::from_millis(250);
    match Audio::play(&track, 0.0) {
        Ok(audio) => {
            let start = Instant::now();
            while start.elapsed() < play_for && !audio.sink.empty() {
                std::thread::sleep(tick);
                report(audio.sink.get_pos(), "playing", "output");
            }
            audio.sink.pause();
            let start = Instant::now();
            while start.elapsed() < pause_for {
                std::thread::sleep(tick);
                report(audio.sink.get_pos(), "paused", "output");
            }
        }
        Err(_) => {
            let mut source = decode(&track.uri).unwrap();
            let per_second = (source.sample_rate() * source.channels() as u32) as usize;
            let (mut done, start) = (0usize, Instant::now());
            while start.elapsed() < play_for {
                let due = (start.elapsed().as_secs_f64() * per_second as f64) as usize;
                while done < due {
                    if source.next().is_none() {
                        return;
                    }
                    done += 1;
                }
                std::thread::sleep(tick);
                report(Duration::from_secs_f64(done as f64 / per_second as f64), "playing", "decode-only");
            }
            let pos = Duration::from_secs_f64(done as f64 / per_second as f64);
            let start = Instant::now();
            while start.elapsed() < pause_for {
                std::thread::sleep(tick);
                report(pos, "paused", "decode-only");
            }
        }
    }
}
