pub mod dsp;
pub mod fmp4;
pub mod link;
pub mod session_reads;
pub mod log;
pub mod lyrics;
pub mod spotify;
use rodio::{Decoder, OutputStream, Sink, Source};
use rusqlite::{params, Connection};
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
};
#[derive(Clone, Default, Debug)]
pub struct Track {
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub ms: u64,
    pub blocked: bool,
    pub cover: String,
}
impl Track {
    pub fn remote(&self) -> bool {
        self.uri.starts_with("spotify:")
    }
    pub fn playlist(&self) -> bool {
        self.uri.starts_with("spotify:playlist:")
    }
    /// Playlist, álbum, podcast ou artista: abre uma lista e toca como contexto.
    pub fn context(&self) -> bool {
        ["playlist", "album", "show", "artist"]
            .iter()
            .any(|k| self.uri.starts_with(&format!("spotify:{k}:")))
    }
    pub fn kind(&self) -> &'static str {
        match self.uri.split(':').nth(1) {
            Some("playlist") => "Playlist",
            Some("album") => "Álbum",
            Some("show") => "Podcast",
            Some("artist") => "Artista",
            _ => "",
        }
    }
    pub fn external(&self) -> bool {
        self.uri.starts_with("https://")
    }
    pub fn query(&self) -> String {
        format!("{} {}", self.title, self.artist).trim().into()
    }
    pub fn local(path: &Path) -> Option<Self> {
        if !matches!(
            path.extension()?.to_str()?.to_lowercase().as_str(),
            "wav" | "mp3" | "ogg" | "flac"
        ) {
            return None;
        }
        let name = path.file_stem()?.to_string_lossy();
        let (artist, title) = name.split_once(" - ").unwrap_or(("Arquivo local", &name));
        Some(Self {
            uri: path.canonicalize().ok()?.to_str()?.into(),
            artist: artist.into(),
            title: title.into(),
            ..Self::default()
        })
    }
}
pub fn demos() -> Vec<Track> {
    ["Órbita", "Maré baixa", "Luz de abril"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| Track {
            title: name.into(),
            uri: format!("demo:{i}"),
            artist: "Fastify • Estudo sonoro".into(),
            ms: 24000,
            blocked: false,
            cover: String::new(),
        })
        .collect()
}
pub fn db_path() -> PathBuf {
    let dir = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Fastify");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("library.sqlite3")
}
pub struct Library(Connection);
impl Library {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let c = Connection::open(path)?;
        c.execute_batch("CREATE TABLE IF NOT EXISTS tracks(uri TEXT PRIMARY KEY,title TEXT,artist TEXT,ms INTEGER,blocked INTEGER);
 CREATE TABLE IF NOT EXISTS prefs(key TEXT PRIMARY KEY,value TEXT);")?;
        // Bancos criados antes da capa não têm a coluna.
        if c.query_row("SELECT COUNT(*) FROM pragma_table_info('tracks') WHERE name='cover'", [], |r| r.get::<_, i64>(0))? == 0 {
            c.execute("ALTER TABLE tracks ADD COLUMN cover TEXT NOT NULL DEFAULT ''", [])?;
        }
        Ok(Self(c))
    }
    pub fn pref(&self, key: &str) -> String {
        self.0
            .query_row("SELECT value FROM prefs WHERE key=?", [key], |r| r.get(0))
            .unwrap_or_default()
    }
    pub fn set(&self, k: &str, v: &str) -> rusqlite::Result<usize> {
        self.0
            .execute("INSERT OR REPLACE INTO prefs VALUES(?,?)", [k, v])
    }
    pub fn save(&mut self, tracks: &[Track]) -> rusqlite::Result<()> {
        let tx = self.0.transaction()?;
        for t in tracks {
            tx.execute(
                "INSERT OR REPLACE INTO tracks(uri,title,artist,ms,blocked,cover) VALUES(?,?,?,?,?,?)",
                params![t.uri, t.title, t.artist, t.ms, t.blocked, t.cover],
            )?;
        }
        tx.commit()
    }
    pub fn remove(&self, uri: &str) -> rusqlite::Result<usize> {
        self.0.execute("DELETE FROM tracks WHERE uri=?", [uri])
    }
    pub fn list(&self) -> rusqlite::Result<Vec<Track>> {
        let mut stmt = self
            .0
            .prepare("SELECT uri,title,artist,ms,blocked,cover FROM tracks ORDER BY rowid DESC")?;
        let rows = stmt.query_map([], |r| {
            Ok(Track {
                uri: r.get(0)?,
                title: r.get(1)?,
                artist: r.get(2)?,
                ms: r.get(3)?,
                blocked: r.get(4)?,
                cover: r.get(5)?,
            })
        })?;
        rows.collect()
    }
}
/// Passa o áudio local pelo equalizador e alimenta o visualizador.
pub struct Fx<S: Source<Item = i16>> {
    inner: S,
    eq: dsp::Eq,
    ch: usize,
    count: u32,
}
impl<S: Source<Item = i16>> Fx<S> {
    pub fn new(inner: S) -> Self {
        let eq = dsp::Eq::new(inner.sample_rate(), inner.channels());
        Self { inner, eq, ch: 0, count: 0 }
    }
}
impl<S: Source<Item = i16>> Iterator for Fx<S> {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        let x = self.inner.next()?;
        let ch = self.ch;
        self.ch = (self.ch + 1) % self.inner.channels().max(1) as usize;
        if ch == 0 {
            self.count = self.count.wrapping_add(1);
            if self.count % 256 == 0 {
                self.eq.tick()
            }
        }
        Some((self.eq.sample(ch, x as f64 / 32768.).clamp(-1., 1.) * 32767.) as i16)
    }
}
impl<S: Source<Item = i16>> Source for Fx<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }
    fn channels(&self) -> u16 {
        self.inner.channels()
    }
    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        self.inner.total_duration()
    }
    fn try_seek(&mut self, pos: std::time::Duration) -> Result<(), rodio::source::SeekError> {
        self.inner.try_seek(pos)
    }
}
pub struct Audio {
    pub sink: Sink,
    _stream: OutputStream,
    pub ms: u64,
}
pub fn decode(uri: &str) -> Result<Decoder<BufReader<File>>, String> {
    let f = File::open(uri).map_err(|_| "Arquivo indisponível. Confira o caminho.")?;
    // O Rodio entra em pânico com alguns MP4 que ele não entende; isso vira um erro comum.
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Decoder::new(BufReader::new(f)))) {
        Ok(r) => r.map_err(|e| format!("Formato de áudio não suportado ({e}).")),
        Err(_) => Err("Formato de áudio não suportado.".into()),
    }
}
impl Audio {
    pub fn play(t: &Track, volume: f32) -> Result<Self, String> {
        let (stream, handle) =
            OutputStream::try_default().map_err(|_| "Nenhuma saída de áudio disponível.")?;
        let sink = Sink::try_new(&handle).map_err(|e| e.to_string())?;
        sink.set_volume(volume);
        dsp::clear_tap();
        let mut ms = t.ms;
        if let Some(i) = t.uri.strip_prefix("demo:") {
            let root = match i {
                "1" => 196.,
                "2" => 164.81,
                _ => 146.83,
            };
            // A single seekable source keeps position continuous across notes.
            let mut pcm = Vec::with_capacity(24000 * 24);
            for j in 0..48 {
                let hz = root * 2f32.powf([0., 7., 12., 14., 15., 12., 7., 3.][j % 8] / 12.);
                for n in 0..12000 {
                    let t = n as f32 / 24000.;
                    let gain = (t * 65.).min(1.) * (1. - 2. * t).powi(2);
                    pcm.push(((std::f32::consts::TAU * hz * t).sin() * gain * 7600.) as i16);
                }
            }
            sink.append(Fx::new(rodio::buffer::SamplesBuffer::new(1, 24000, pcm)));
        } else {
            let source = decode(&t.uri)?;
            ms = source
                .total_duration()
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            sink.append(Fx::new(source))
        }
        Ok(Self {
            sink,
            _stream: stream,
            ms,
        })
    }
}
pub fn web_link(raw: &str) -> Option<String> {
    let u = url::Url::parse(raw.trim()).ok()?;
    let host = u.host_str()?;
    if u.scheme() != "https" || !u.username().is_empty() || u.password().is_some() {
        return None;
    }
    if ["youtube.com", "youtu.be", "soundcloud.com"]
        .iter()
        .any(|h| host == *h || host.ends_with(&format!(".{h}")))
    {
        Some(u.to_string())
    } else {
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_db() {
        let mut db = Library::open(Path::new(":memory:")).unwrap();
        db.save(&demos()).unwrap();
        db.save(&demos()).unwrap();
        assert_eq!(db.list().unwrap().len(), 3);
        db.remove("demo:1").unwrap();
        assert_eq!(db.list().unwrap().len(), 2);
        db.set("theme", "Mar").unwrap();
        assert_eq!(db.pref("theme"), "Mar")
    }
    #[test]
    fn access() {
        assert!(web_link("https://youtu.be/abc").is_some());
        assert!(web_link("https://soundcloud.com.bad.example").is_none());
        let t=spotify::track(&serde_json::json!({"item":{"uri":"spotify:track:x","restrictions":{"reason":"market"}}})).unwrap();
        assert!(t.blocked && t.remote())
    }
    #[test]
    fn pcm() {
        let mut wav=b"RIFF\x28\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x40\x1f\x00\x00\x80\x3e\x00\x00\x02\x00\x10\x00data\x04\x00\x00\x00".to_vec();
        wav.extend([0, 0, 0x10, 0x20]);
        let mut s = Decoder::new(std::io::Cursor::new(wav)).unwrap();
        assert_eq!(s.sample_rate(), 8000);
        assert_eq!(s.next(), Some(0));
        assert!(s.next().unwrap() > 0)
    }
}
