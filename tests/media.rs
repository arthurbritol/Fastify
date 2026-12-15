use fastify::{decode, Audio, Track};
use rodio::Source;
use std::{path::Path, time::Duration};
#[test]
#[ignore = "requer quatro arquivos gerados por fixtures.py"]
fn media_files() {
    let folder = std::env::var("FASTIFY_FIXTURES").unwrap();
    for ext in ["mp3", "wav", "flac", "ogg"] {
        let path = Path::new(&folder).join(format!("Faixa.{ext}"));
        let track = Track::local(&path).unwrap();
        let mut d = decode(&track.uri).unwrap();
        assert_eq!(d.sample_rate(), 44100);
        assert_eq!(d.channels(), 2);
        let samples = d.by_ref().take(88200).collect::<Vec<_>>();
        assert_eq!(samples.len(), 88200);
        assert!(samples.iter().any(|s| s.unsigned_abs() > 200));
        if ext == "mp3" {
            d.try_seek(Duration::from_secs(2)).unwrap();
            assert!(d.next().is_some());
        }
        println!("{ext}: {} samples", samples.len());
    }
}
#[test]
#[ignore = "requer uma saída de áudio"]
fn audio_output() {
    let path = std::env::var("FASTIFY_SOUND_TEST").unwrap();
    let track = Track::local(Path::new(&path)).unwrap();
    let player = Audio::play(&track, 0.25).unwrap();
    player.sink.pause();
    assert!(player.sink.is_paused());
    player.sink.play();
    player.sink.sleep_until_end();
    assert!(player.sink.empty());
}
