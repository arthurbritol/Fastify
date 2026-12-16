#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use eframe::egui::{Color32 as C, *};
use fastify::{
    spotify::{Job, Reply},
    *,
};
use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, Sender},
    time::{Duration, Instant},
};
mod cover;
mod desktop;
mod view;

const HOME: &str = "Início";
const MINE: &str = "Minha lista";
const PLAYLISTS: &str = "Playlists";
const LIKED: &str = "Curtidas";
const ALBUMS: &str = "Álbuns";
const ARTISTS: &str = "Artistas";
const SHOWS: &str = "Podcasts";
const SEARCH: &str = "Resultados";
const QUEUE: &str = "Fila";
const DEMO: &str = "Demonstração";
const ACCOUNT: &str = "Spotify Connect";
const LINKS: &str = "Links";
const LYRICS: &str = "Letras";
const SETTINGS: &str = "Ajustes";
const EQ: &str = "Equalizador";
const VIS: &str = "Visualizador";
const PLAYLISTS_KEY: u64 = u64::MAX;
const CONTENT: &str = "Faixas";
const THEMES: [&str; 7] = ["Violeta", "Mar", "Sol", "Escuro", "Claro", "Sistema", "Personalizado"];
fn encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
fn time(ms: u64) -> String {
    format!("{}:{:02}", ms / 60000, ms / 1000 % 60)
}
fn search_key(s: &str) -> String {
    s.to_lowercase()
        .replace(['á', 'à', 'â', 'ã'], "a")
        .replace(['é', 'ê'], "e")
        .replace(['í'], "i")
        .replace(['ó', 'ô', 'õ'], "o")
        .replace(['ú'], "u")
        .replace('ç', "c")
}
fn screen_path(name: &str, query: &str, playlist: &str, offset: usize) -> String {
    let tail = format!("limit=10&offset={offset}");
    match name {
        PLAYLISTS => format!("me/playlists?{tail}"),
        LIKED => format!("me/tracks?{tail}"),
        ALBUMS => format!("me/albums?{tail}"),
        ARTISTS => "me/following?type=artist&limit=50".into(),
        SHOWS => format!("me/shows?{tail}"),
        CONTENT => {
            let id = encode(playlist.rsplit(':').next().unwrap_or(""));
            match playlist.split(':').nth(1) {
                Some("album") => format!("albums/{id}/tracks?{tail}"),
                Some("show") => format!("shows/{id}/episodes?{tail}"),
                Some("artist") => format!("artists/{id}/top-tracks?market=from_token"),
                _ => format!("playlists/{id}/items?{tail}"),
            }
        }
        QUEUE => "me/player/queue".into(),
        _ => format!("search?type=track&q={}&{tail}", encode(query)),
    }
}
struct App {
    db: Library,
    library: Vec<Track>,
    rows: Vec<Track>,
    queue: Vec<Track>,
    index: usize,
    audio: Option<Audio>,
    now: Track,
    playing: bool,
    position: u64,
    volume: f32,
    stamp: Instant,
    tab: &'static str,
    theme: usize,
    query: String,
    last_query: String,
    playlist: String,
    offset: usize,
    next: bool,
    version: u64,
    tx: Sender<Job>,
    rx: Receiver<Result<Reply, String>>,
    connected: bool,
    busy: bool,
    devices: Vec<(String, String)>,
    device: String,
    status: String,
    poll: Instant,
    link: String,
    label: String,
    alternatives: Option<Track>,
    videos: Vec<Track>,
    video_key: String,
    video_request: u64,
    capture: bool,
    frames: u32,
    fetch_tx: Sender<Result<link::Fetched, String>>,
    fetch_rx: Receiver<Result<link::Fetched, String>>,
    fetching: bool,
    ctx: Context,
    covers: std::cell::RefCell<cover::Covers>,
    lyrics: Option<lyrics::Lyrics>,
    lyrics_uri: String,
    lyrics_note: String,
    lyrics_key: u64,
    lyrics_tx: Sender<(u64, Result<Option<lyrics::Lyrics>, String>)>,
    lyrics_rx: Receiver<(u64, Result<Option<lyrics::Lyrics>, String>)>,
    lyrics_line: Option<usize>,
    my_playlists: Vec<Track>,
    content_cover: String,
    accent: [u8; 3],
    client_id: String,
    web_on: bool,
    vis: Vec<f32>,
    vis_wave: bool,
    tray: bool,
    autostart: bool,
    quitting: bool,
    start_minimized: bool,
    booted: Instant,
    desktop: Option<desktop::Desktop>,
}
impl App {
    fn new(ctx: &Context, db: Library, capture: bool) -> Self {
        let (tx, rx) = spotify::worker(ctx.clone());
        let marker = log::data_dir().join("desktop.starting");
        let (fetch_tx, fetch_rx) = std::sync::mpsc::channel();
        let (lyrics_tx, lyrics_rx) = std::sync::mpsc::channel();
        let theme = THEMES
            .iter()
            .position(|t| *t == db.pref("theme"))
            .unwrap_or(0);
        let library = db.list().unwrap_or_default();
        let mut s = Self {
            db,
            library,
            rows: vec![],
            queue: vec![],
            index: 0,
            audio: None,
            now: Track::default(),
            playing: false,
            position: 0,
            volume: 0.55,
            stamp: Instant::now(),
            tab: HOME,
            theme,
            query: String::new(),
            last_query: String::new(),
            playlist: String::new(),
            offset: 0,
            next: false,
            version: 0,
            tx,
            rx,
            connected: false,
            busy: false,
            devices: vec![],
            device: String::new(),
            status: String::new(),
            poll: Instant::now(),
            link: String::new(),
            label: String::new(),
            alternatives: None,
            videos: vec![],
            video_key: String::new(),
            video_request: 0,
            capture,
            frames: 0,
            fetch_tx,
            fetch_rx,
            fetching: false,
            ctx: ctx.clone(),
            covers: std::cell::RefCell::new(cover::Covers::new(ctx)),
            lyrics: None,
            lyrics_uri: String::new(),
            lyrics_note: String::new(),
            lyrics_key: 0,
            lyrics_tx,
            lyrics_rx,
            lyrics_line: None,
            my_playlists: vec![],
            content_cover: String::new(),
            accent: [0x7a, 0xe3, 0xca],
            client_id: String::new(),
            web_on: spotify::web_client().is_some(),
            vis: vec![],
            vis_wave: false,
            tray: false,
            autostart: false,
            quitting: false,
            start_minimized: std::env::args().any(|s| s == "--minimizado"),
            desktop: if capture || marker.exists() {
                if marker.exists() {
                    log::line("desktop: integração desativada porque a execução anterior fechou durante a inicialização");
                }
                None
            } else {
                // Se o app fechar antes do marcador sair, a próxima execução não liga
                // a bandeja nem as teclas de mídia. Assim um problema nativo não prende o usuário.
                let _ = std::fs::write(&marker, "");
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| desktop::start(ctx))).ok().flatten()
            },
            booted: Instant::now(),
        };
        s.accent = u32::from_str_radix(&s.db.pref("accent"), 16)
            .map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8])
            .unwrap_or(s.accent);
        dsp::load(&s.db.pref("eq"));
        if !capture {
            if let Some(c) = log::last_crash() {
                s.status = format!("O Fastify fechou com erro na última vez ({c}). Detalhes em Ajustes > Registro.");
            }
            if log::data_dir().join("spotify").join("credentials.json").exists() {
                s.busy = true;
                s.status = "Reconectando ao Spotify…".into();
                s.send(Job::Resume)
            }
        }
        s.client_id = s.db.pref("client_id");
        s.tray = s.db.pref("tray") == "1";
        s.autostart = s.db.pref("autostart") == "1";
        s.navigate(HOME, 0);
        let paths = std::env::args_os()
            .skip(1)
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .collect::<Vec<_>>();
        if !capture && !paths.is_empty() {
            s.import(paths);
            if !s.rows.is_empty() {
                s.play(0)
            }
        }
        s
    }
    fn send(&mut self, j: Job) {
        if self.tx.send(j).is_err() {
            self.status = "Falha na conexão. Reinicie o Fastify.".into()
        }
    }
    fn refresh(&mut self) {
        match self.db.list() {
            Ok(list) => self.library = list,
            Err(e) => self.status = e.to_string(),
        }
    }
    fn save(&mut self, t: Track) {
        if let Err(e) = self.db.save(&[t]) {
            self.status = e.to_string();
            return;
        }
        self.refresh();
        self.status = "Salvo em Minha lista".into()
    }
    fn import(&mut self, paths: Vec<PathBuf>) {
        let batch: Vec<_> = paths.iter().rev().filter_map(|p| Track::local(p)).collect();
        if batch.is_empty() {
            self.status = "Escolha arquivos MP3, FLAC, WAV ou OGG.".into();
            return;
        }
        if let Err(e) = self.db.save(&batch) {
            self.status = e.to_string();
            return;
        }
        self.refresh();
        self.navigate(MINE, 0);
        self.status = format!("{} arquivo(s) adicionado(s)", batch.len())
    }
    fn browse(&mut self) {
        #[cfg(windows)]
        if let Some(files) = rfd::FileDialog::new()
            .add_filter("Música", &["mp3", "wav", "ogg", "flac"])
            .pick_files()
        {
            self.import(files)
        }
        #[cfg(not(windows))]
        {
            self.status = "Arraste seus arquivos para esta janela.".into()
        }
    }
    fn navigate(&mut self, tab: &'static str, offset: usize) {
        self.status.clear();
        self.version += 1;
        self.next = false;
        self.offset = offset;
        self.rows.clear();
        self.tab = tab;
        match tab {
            HOME => {
                self.rows = self.library.iter().take(12).cloned().collect();
                if self.rows.is_empty() {
                    self.rows = demos()
                }
            }
            DEMO => self.rows = demos(),
            MINE => self.rows = self.library.clone(),
            ACCOUNT | LINKS | LYRICS | SETTINGS | EQ | VIS => (),
            QUEUE if !self.now.remote() && !self.queue.is_empty() => self.rows = self.queue.clone(),
            SEARCH if !self.connected => {
                let q = search_key(&self.last_query);
                self.rows = self
                    .library
                    .iter()
                    .cloned()
                    .chain(demos())
                    .filter(|t| search_key(&t.query()).contains(&q))
                    .collect();
            }
            _ if !self.connected => {
                self.tab = ACCOUNT;
                self.status = "Conecte sua conta para ver esta seção.".into()
            }
            _ => {
                self.status = "Consultando o Spotify…".into();
                self.send(Job::Browse(
                    self.version,
                    screen_path(tab, &self.last_query, &self.playlist, offset),
                ));
            }
        }
    }
    fn search(&mut self, q: String) {
        if q.trim().is_empty() {
            self.navigate(HOME, 0);
            return;
        }
        self.last_query = q.trim().to_owned();
        self.query = self.last_query.clone();
        self.navigate(SEARCH, 0)
    }
    fn control(&mut self, path: String) {
        self.send(Job::Control(path, self.device.clone()))
    }
    fn alternatives(&mut self, t: Track) {
        self.video_request += 1;
        self.videos.clear();
        if !self.video_key.trim().is_empty() {
            self.send(Job::Videos(
                self.video_request,
                t.query(),
                self.video_key.trim().to_owned(),
            ))
        }
        self.alternatives = Some(t);
    }
    fn play(&mut self, i: usize) {
        let Some(t) = self.rows.get(i).cloned() else {
            return;
        };
        if t.blocked {
            self.alternatives(t);
            return;
        }
        if t.external() {
            self.open_link(&t.uri);
            return;
        }
        if t.remote() {
            if !self.connected {
                self.navigate(ACCOUNT, 0);
                return;
            }
            self.audio.take();
            self.playing = false;
            self.now = Track::default();
            self.position = 0;
            self.queue.clear();
            let uris = self.rows[i..]
                .iter()
                .filter(|x| x.remote() && !x.blocked && !x.context())
                .take(50)
                .map(|x| x.uri.clone())
                .collect();
            self.status = "Enviando ao Spotify Connect…".into();
            self.send(Job::Play(t, self.device.clone(), uris));
            return;
        }
        self.queue = self
            .rows
            .iter()
            .filter(|x| !x.remote() && !x.external())
            .cloned()
            .collect();
        let index = self.queue.iter().position(|x| x.uri == t.uri).unwrap_or(0);
        self.local(index)
    }
    fn local(&mut self, i: usize) {
        let Some(t) = self.queue.get(i).cloned() else {
            return;
        };
        if self.now.remote() && self.playing {
            self.control("pause".into())
        }
        self.audio.take();
        self.playing = false;
        match Audio::play(&t, self.volume) {
            Ok(a) => {
                self.now = t;
                self.now.ms = a.ms;
                self.audio = Some(a);
                self.index = i;
                self.position = 0;
                self.playing = true;
                self.status.clear()
            }
            Err(e) => self.status = e,
        }
    }
    fn skip(&mut self, forward: bool) {
        if self.now.remote() {
            self.control(if forward { "next" } else { "previous" }.into())
        } else if !self.queue.is_empty() {
            let n = self.queue.len();
            self.local((self.index + if forward { 1 } else { n - 1 }) % n)
        } else {
            self.play(0)
        }
    }
    fn toggle(&mut self) {
        if self.now.remote() {
            self.control(if self.playing { "pause" } else { "play" }.into())
        } else if let Some(a) = &self.audio {
            if a.sink.empty() {
                self.local(self.index);
                return;
            }
            if self.playing {
                a.sink.pause()
            } else {
                a.sink.play()
            }
            self.playing = !self.playing
        } else {
            self.play(0)
        }
    }
    /// Links do YouTube e do SoundCloud viram áudio e tocam no Fastify; o resto abre no navegador.
    fn enqueue(&mut self, t: Track) {
        if t.context() || t.blocked || t.external() {
            self.status = "Só faixas e episódios entram na fila.".into();
        } else if t.remote() {
            if self.connected {
                self.send(Job::Enqueue(t.uri.clone(), self.device.clone()))
            } else {
                self.navigate(ACCOUNT, 0)
            }
        } else {
            if self.queue.is_empty() && self.now.uri != t.uri && !self.now.title.is_empty() && !self.now.remote() {
                self.queue.push(self.now.clone());
                self.index = 0
            }
            self.queue.push(t);
            self.status = "Adicionada à fila.".into()
        }
    }
    fn want_lyrics(&mut self) {
        let t = self.now.clone();
        self.lyrics_uri = t.uri.clone();
        self.lyrics_key += 1;
        self.lyrics = None;
        self.lyrics_line = None;
        self.lyrics_note = "Buscando a letra…".into();
        if t.remote() && self.connected {
            self.send(Job::Lyrics(self.lyrics_key, t));
        } else {
            self.lrclib(self.lyrics_key, t)
        }
    }
    fn lrclib(&mut self, key: u64, t: Track) {
        let (tx, ctx) = (self.lyrics_tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let secs = (if t.ms > 0 { t.ms } else { 0 }) / 1000;
            let artist = if t.artist == "Arquivo local" { "" } else { &t.artist };
            let _ = tx.send((key, lyrics::lrclib(artist, &t.title, "", secs)));
            ctx.request_repaint()
        });
    }
    fn open_link(&mut self, s: &str) {
        if !link::fetchable(s) {
            return self.external(s);
        }
        if self.fetching {
            self.status = "Aguarde a conversão do link anterior.".into();
            return;
        }
        if let Some(a) = &self.audio {
            a.sink.pause();
            self.playing = false
        }
        if self.now.remote() && self.playing {
            self.control("pause".into())
        }
        self.fetching = true;
        self.status = "Convertendo o link em áudio… Na primeira vez baixa o conversor (yt-dlp).".into();
        let (url, tx, ctx) = (s.to_owned(), self.fetch_tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(link::fetch(&url));
            ctx.request_repaint()
        });
    }
    fn external(&mut self, s: &str) {
        if let Some(a) = &self.audio {
            a.sink.pause();
            self.playing = false
        }
        if self.now.remote() && self.playing {
            self.control("pause".into())
        }
        if let Err(e) = webbrowser::open(s) {
            self.status = e.to_string()
        }
    }
    fn tick(&mut self, ctx: &Context) {
        self.covers.borrow_mut().poll(ctx);
        if self.booted.elapsed() < Duration::from_secs(6) {
            ctx.request_repaint_after(Duration::from_secs(7))
        }
        if self.booted.elapsed() > Duration::from_secs(6) {
            let _ = std::fs::remove_file(log::data_dir().join("desktop.starting"));
        }
        if std::mem::take(&mut self.start_minimized) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
        }
        let cmds: Vec<_> = self.desktop.iter().flat_map(|d| d.rx.try_iter()).collect();
        for cmd in cmds {
            match cmd {
                desktop::Cmd::Toggle => self.toggle(),
                desktop::Cmd::Next => self.skip(true),
                desktop::Cmd::Prev => self.skip(false),
                desktop::Cmd::Show => {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus)
                }
                desktop::Cmd::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close)
                }
            }
        }
        // Com a bandeja ligada, fechar a janela só a minimiza e a música continua.
        if self.tray
            && !self.quitting
            && self.desktop.is_some()
            && ctx.input(|i| i.viewport().close_requested())
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
        }
        if self.tab == LYRICS && !self.now.title.is_empty() && self.now.uri != self.lyrics_uri {
            self.want_lyrics()
        }
        while let Ok((key, res)) = self.lyrics_rx.try_recv() {
            if key == self.lyrics_key {
                match res {
                    Ok(Some(l)) => {
                        self.lyrics_note.clear();
                        self.lyrics = Some(l)
                    }
                    Ok(None) => self.lyrics_note = "Nenhuma letra encontrada para esta faixa.".into(),
                    Err(e) => self.lyrics_note = e,
                }
            }
        }
        while let Ok(res) = self.fetch_rx.try_recv() {
            self.fetching = false;
            match res {
                Ok(f) => {
                    self.queue = vec![Track {
                        uri: f.path.to_string_lossy().into_owned(),
                        title: f.title,
                        artist: f.artist,
                        cover: f.cover,
                        ..Track::default()
                    }];
                    self.local(0)
                }
                Err(e) => self.status = e,
            }
        }
        while let Ok(res) = self.rx.try_recv() {
            match res {
                Err(e) => {
                    self.busy = false;
                    self.status = e;
                    self.poll = Instant::now() + Duration::from_secs(60)
                }
                Ok(Reply::Videos(key, items)) => {
                    if key == self.video_request {
                        self.videos = items
                    }
                }
                Ok(Reply::Connected(device)) => {
                    self.connected = true;
                    self.device = device;
                    self.busy = false;
                    self.status = "Spotify conectado. O Fastify é o dispositivo de reprodução.".into();
                    // O dispositivo é este computador; a lista de aparelhos só é pedida
                    // quando o usuário atualiza, para poupar a cota da API.
                    self.devices = vec![(self.device.clone(), "Fastify (este computador)".into())];
                }
                Ok(Reply::LoggedOut) => {
                    self.my_playlists.clear();
                    self.connected = false;
                    self.devices.clear();
                    self.device.clear();
                    if self.now.remote() {
                        self.now = Track::default();
                        self.position = 0;
                        self.playing = false
                    }
                    self.navigate(HOME, 0)
                }
                Ok(Reply::List(PLAYLISTS_KEY, tracks, _)) => self.my_playlists = tracks,
                Ok(Reply::Silent) => self.status.clear(),
                Ok(Reply::WebConnected) => {
                    self.busy = false;
                    self.web_on = true;
                    self.status = "Client ID conectado. Busca, álbuns, artistas e fila usam a cota do seu app.".into()
                }
                Ok(Reply::WebRemoved) => {
                    self.web_on = false;
                    self.status = "Client ID removido.".into()
                }
                Ok(Reply::Queued) => self.status = "Adicionada à fila.".into(),
                Ok(Reply::AddedToPlaylist) => self.status = "Adicionada à playlist.".into(),
                Ok(Reply::List(k, mut tracks, next)) => {
                    if k == self.version {
                        // Faixas de álbum não trazem capa própria.
                        if self.tab == CONTENT {
                            for t in tracks.iter_mut().filter(|t| t.cover.is_empty()) {
                                t.cover = self.content_cover.clone()
                            }
                        }
                        self.rows = tracks;
                        self.next = next;
                        self.status.clear()
                    }
                }
                Ok(Reply::Devices(dev)) => {
                    self.devices = dev;
                    if self.devices.is_empty() {
                        self.status =
                            "Abra o Spotify em um dispositivo e clique em Atualizar.".into()
                    } else {
                        self.status.clear()
                    }
                }
                Ok(Reply::Lyrics(key, found)) => {
                    if key == self.lyrics_key {
                        match found {
                            Some(l) => {
                                self.lyrics_note.clear();
                                self.lyrics = Some(l)
                            }
                            None => {
                                let t = self.now.clone();
                                self.lrclib(key, t)
                            }
                        }
                    }
                }
                Ok(Reply::Changed) => {
                    if self.audio.is_none() {
                        self.status.clear();
                        self.send(Job::Status);
                        self.poll = Instant::now() + Duration::from_secs(2)
                    }
                }
                Ok(Reply::State(state)) => {
                    if self.audio.is_none() {
                        if let Some((t, ms, running)) = state {
                            self.now = t;
                            self.position = ms;
                            self.playing = running;
                            self.stamp = Instant::now()
                        } else {
                            self.playing = false;
                            self.status = "Abra o Spotify no dispositivo e tente novamente.".into()
                        }
                    }
                }
            }
        }
        if let Some(a) = &self.audio {
            self.position = a.sink.get_pos().as_millis() as u64;
            if self.playing && a.sink.empty() {
                self.playing = false;
                if self.index + 1 < self.queue.len() {
                    self.local(self.index + 1)
                }
            }
        }
        if self.now.remote() && self.connected {
            if self.playing {
                let d = self.stamp.elapsed();
                self.position = (self.position + d.as_millis() as u64).min(self.now.ms);
                self.stamp = Instant::now()
            }
            if Instant::now() >= self.poll {
                self.send(Job::Status);
                self.poll = Instant::now() + Duration::from_secs(45)
            }
        }
        if self.playing || self.capture {
            ctx.request_repaint_after(Duration::from_millis(250))
        }
    }
}
fn main() -> eframe::Result {
    let capture = std::env::args().any(|s| s == "--smoke");
    if !capture {
        log::install_panic_hook()
    }
    let db = Library::open(
        if capture {
            PathBuf::from(":memory:")
        } else {
            db_path()
        }
        .as_path(),
    )
    .expect("Erro ao abrir a biblioteca SQLite");
    let mut options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1120., 760.])
            .with_min_inner_size([920., 620.]),
        ..Default::default()
    };
    // The default GPU heap is sized for games. This UI has few textures.
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        setup.power_preference = wgpu::PowerPreference::LowPower;
        let defaults = setup.device_descriptor.clone();
        setup.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut d = defaults(adapter);
            d.memory_hints = wgpu::MemoryHints::MemoryUsage;
            d
        });
    }
    eframe::run_native(
        "Fastify",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, db, capture)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes() {
        assert_eq!(
            screen_path(SEARCH, "Luz & mar", "", 0),
            "search?type=track&q=Luz+%26+mar&limit=10&offset=0"
        );
        assert_eq!(
            screen_path(CONTENT, "", "spotify:playlist:abc", 10),
            "playlists/abc/items?limit=10&offset=10"
        );
        assert_eq!(
            screen_path(CONTENT, "", "spotify:album:xyz", 0),
            "albums/xyz/tracks?limit=10&offset=0"
        );
        assert_eq!(screen_path(ALBUMS, "", "", 20), "me/albums?limit=10&offset=20");
        assert_eq!(search_key("MARÉ"), "mare");
    }
    #[test]
    fn navigate() {
        let ctx = Context::default();
        let db = Library::open(std::path::Path::new(":memory:")).unwrap();
        let mut app = App::new(&ctx, db, true);
        app.search("mare".into());
        assert_eq!(app.rows.len(), 1);
        app.save(app.rows[0].clone());
        app.navigate(MINE, 0);
        assert_eq!(app.rows[0].title, "Maré baixa");
        app.navigate(PLAYLISTS, 0);
        assert_eq!(app.tab, ACCOUNT);
    }
}
