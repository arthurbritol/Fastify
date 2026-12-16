//! Spotify Connect. All HTTP and OAuth work stays off the UI thread.
use crate::Track;
use librespot_connect::{ConnectConfig, LoadRequest, LoadRequestOptions, Spirc};
use librespot_core::{
    authentication::Credentials,
    cache::Cache, config::DeviceType, config::SessionConfig,
    session::Session as Account,
    SpotifyUri,
};
use librespot_oauth::OAuthClientBuilder;
use librespot_playback::{
    audio_backend::{self, Sink, SinkResult},
    convert::Converter,
    decoder::AudioPacket,
    config::{AudioFormat, PlayerConfig},
    mixer::{softmixer::SoftMixer, Mixer, MixerConfig},
    player::{Player, PlayerEvent},
};
use serde_json::{json, Value as V};
use url::Url;
use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use std::sync::mpsc::*;

/// Login normal da conta Spotify no navegador. Não exige Client ID do usuário.
const REDIRECT: &str = "http://127.0.0.1:8898/login";
/// Endereço que o usuário cadastra no app dele; a porta difere da do login de reprodução.
pub const WEB_REDIRECT: &str = "http://127.0.0.1:8989/login";
const WEB_SCOPES: &[&str] = &[
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-private",
    "playlist-read-private",
    "playlist-read-collaborative",
    "playlist-modify-private",
    "playlist-modify-public",
    "user-library-read",
    "user-follow-read",
]; 
const SCOPES: &[&str] = &[
    "streaming",
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-private",
    "playlist-read-private",
    "playlist-read-collaborative",
    "user-library-read",
    "user-follow-read",
    "playlist-modify-private",
    "playlist-modify-public",
];
type R<T> = Result<T, String>;
pub enum Job {
    Login,
    Resume,
    Logout,
    /// Client ID próprio (opcional): a Web API passa a usar a cota do app do usuário.
    WebLogin(String),
    WebLogout,
    Devices,
    Status,
    Browse(u64, String),
    Videos(u64, String, String),
    Play(Track, String, Vec<String>),
    Control(String, String),
    Lyrics(u64, Track),
    Enqueue(String, String),
    AddToPlaylist(String, String),
}
impl Job {
    fn label(&self) -> &'static str {
        match self {
            Job::Login => "login",
            Job::Resume => "resume",
            Job::Logout => "logout",
            Job::WebLogin(_) => "web-login",
            Job::WebLogout => "web-logout",
            Job::Devices => "devices",
            Job::Status => "status",
            Job::Browse(..) => "browse",
            Job::Videos(..) => "videos",
            Job::Play(..) => "play",
            Job::Control(..) => "control",
            Job::Lyrics(..) => "lyrics",
            Job::Enqueue(..) => "queue",
            Job::AddToPlaylist(..) => "playlist",
        }
    }
}
pub enum Reply {
    Connected(String),
    Videos(u64, Vec<Track>),
    List(u64, Vec<Track>, bool),
    Devices(Vec<(String, String)>),
    State(Option<(Track, u64, bool)>),
    Changed,
    Queued,
    AddedToPlaylist,
    /// Comando enviado ao player do Fastify; o estado volta pelos eventos.
    Silent,
    WebConnected,
    WebRemoved,
    LoggedOut,
    Lyrics(u64, Option<crate::lyrics::Lyrics>),
}
pub fn worker(ctx: eframe::egui::Context) -> (Sender<Job>, Receiver<R<Reply>>) {
    let (tx, rx) = channel::<Job>();
    let (out, events) = channel();
    thread::spawn(move || {
        let mut api = Session {
            http: ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(15))
                .redirects(0)
                .build(),
            access: String::new(),
            expiry: Instant::now(),
            link: None,
            cache: Default::default(),
            out: out.clone(),
            ctx: ctx.clone(),
            live: Default::default(),
            own: String::new(),
        };
        for job in rx {
            // Um panic na thread não pode deixar a interface esperando para sempre.
            let label = job.label();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| api.process(job)))
                .unwrap_or_else(|_| Err("Erro interno ao falar com o Spotify. Tente novamente.".into()));
            if let Err(e) = &result {
                crate::log::line(&format!("spotify {label}: {e}"))
            }
            if out.send(result).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    });
    (tx, events)
}
/// Envolve a saída do librespot para aplicar o equalizador e alimentar o visualizador.
struct FxSink(Box<dyn Sink>, crate::dsp::Eq);
impl Sink for FxSink {
    fn start(&mut self) -> SinkResult<()> {
        self.0.start()
    }
    fn stop(&mut self) -> SinkResult<()> {
        self.0.stop()
    }
    fn write(&mut self, mut packet: AudioPacket, converter: &mut Converter) -> SinkResult<()> {
        if let AudioPacket::Samples(samples) = &mut packet {
            self.1.tick();
            for (i, s) in samples.iter_mut().enumerate() {
                *s = self.1.sample(i % 2, *s).clamp(-1., 1.)
            }
        }
        self.0.write(packet, converter)
    }
}
fn web_paths() -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = crate::log::data_dir().join("spotify");
    (dir.join("web_client"), dir.join("web_refresh"))
}
/// Client ID próprio e seu token de renovação, se o usuário configurou.
pub fn web_client() -> Option<(String, String)> {
    let (c, r) = web_paths();
    let (c, r) = (std::fs::read_to_string(c).ok()?, std::fs::read_to_string(r).ok()?);
    (!c.trim().is_empty() && !r.trim().is_empty()).then(|| (c.trim().to_owned(), r.trim().to_owned()))
}
pub fn valid_client_id(s: &str) -> bool {
    // 32 caracteres hexadecimais, como os do painel do Spotify.
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn refresh_path() -> std::path::PathBuf {
    crate::log::data_dir().join("spotify").join("refresh_token")
}
fn save_refresh(token: &str) {
    let path = refresh_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, token);
}
static RETRY_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}
fn limit_message(wait: u64) -> String {
    if web_client().is_some() {
        format!("Limite do Spotify. Tente de novo em {wait} s.")
    } else {
        format!("Limite do Spotify. Tente de novo em {wait} s. Para não depender da cota compartilhada, use seu próprio Client ID em Ajustes > Avançado.")
    }
}
fn error(e: ureq::Error) -> String {
    // Registra o endereço e o motivo que o Spotify informou, para diagnosticar.
    let e = match e {
        ureq::Error::Status(code, resp) if code != 429 => {
            let url = resp.get_url().to_owned();
            let body = resp.into_string().unwrap_or_default();
            let why = serde_json::from_str::<V>(&body)
                .ok()
                .and_then(|v| v["error"]["message"].as_str().map(str::to_owned))
                .unwrap_or_else(|| body.chars().take(200).collect());
            crate::log::line(&format!("spotify {code} em {url}: {why}"));
            if code == 403 && !why.is_empty() {
                return format!("Spotify negou o acesso: {why}");
            }
            return match code {
                401 => "Sessão expirada. Conecte novamente.".into(),
                404 => "Dispositivo ou conteúdo indisponível. Abra o Spotify no aparelho e atualize.".into(),
                _ => format!("Spotify {code}. Confira a conta, o app e a faixa selecionada."),
            };
        }
        other => other,
    };
    match e {
        ureq::Error::Status(401, _) => "Sessão expirada. Conecte novamente.",
        ureq::Error::Status(403, _) => {
            "Spotify negou o acesso. Confira o plano Premium e as permissões do app."
        }
        ureq::Error::Status(404, _) => {
            "Dispositivo ou conteúdo indisponível. Abra o Spotify no aparelho e atualize."
        }
        ureq::Error::Status(429, resp) => {
            // O app usa o Client ID público do librespot, cuja cota é compartilhada.
            // Respeita o Retry-After e não insiste enquanto ele não passa.
            let wait = resp
                .header("retry-after")
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(30)
                .clamp(1, 3600);
            RETRY_AT.store(unix() + wait, std::sync::atomic::Ordering::Relaxed);
            crate::log::line(&format!("spotify: 429, aguardar {wait} s"));
            return limit_message(wait);
        }
        ureq::Error::Status(code, _) => {
            return format!("Spotify {code}. Confira a conta, o app e a faixa selecionada.")
        }
        _ => "Falha de conexão com o Spotify.",
    }
    .into()
}
/// Dispositivo Spotify Connect do Fastify: sessão, reprodutor e laço de controle.
struct Link {
    rt: tokio::runtime::Runtime,
    account: Account,
    spirc: Spirc,
}
struct Session {
    http: ureq::Agent,
    access: String,
    expiry: Instant,
    link: Option<Link>,
    /// Respostas de listas por caminho, para não repetir pedidos ao navegar.
    cache: std::collections::HashMap<String, (Instant, Vec<Track>, bool)>,
    out: Sender<R<Reply>>,
    ctx: eframe::egui::Context,
    /// O que o player do Fastify está tocando, vindo dos eventos do librespot.
    live: Live,
    /// ID do dispositivo Spotify Connect do Fastify.
    own: String,
}
type Live = Arc<std::sync::Mutex<Option<(Track, u64, bool, Instant)>>>;
fn string(v: &V) -> String {
    v.as_str().unwrap_or("").into()
}
pub fn track(v: &V) -> Option<Track> {
    // Itens de biblioteca vêm embrulhados (`added_at` + `album`/`show`/`track`/`item`).
    let wrapped = v.get("added_at").is_some();
    let t = v
        .get("item")
        .or(v.get("track"))
        .or(if wrapped { v.get("album").or(v.get("show")) } else { None })
        .unwrap_or(v);
    let uri = string(&t["uri"]);
    let kind = uri.split(':').nth(1).unwrap_or("").to_owned();
    if !matches!(kind.as_str(), "track" | "episode" | "playlist" | "album" | "show" | "artist") {
        return None;
    }
    let mut artist = t["artists"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|a| string(&a["name"]))
        .collect::<Vec<_>>()
        .join(", ");
    match kind.as_str() {
        "playlist" => artist = string(&t["owner"]["display_name"]),
        "show" => artist = string(&t["publisher"]),
        "episode" => artist = string(&t["show"]["publisher"]),
        "artist" => artist = "Artista".into(),
        _ => (),
    }
    // O Spotify lista da maior para a menor; a segunda (300 px) basta e é leve.
    let images = t["album"]["images"].as_array().or(t["images"].as_array()).or(t["show"]["images"].as_array());
    let cover = images
        .and_then(|i| i.get(1).or(i.first()))
        .map(|i| string(&i["url"]))
        .unwrap_or_default();
    Some(Track {
        cover,
        title: string(&t["name"]),
        artist,
        uri,
        ms: t["duration_ms"].as_u64().unwrap_or(0),
        blocked: t["is_playable"] == false || !t["restrictions"]["reason"].is_null(),
    })
}
impl Session {
    /// `resume`: usa a sessão salva em vez de pedir o login no navegador.
    fn connect(&mut self, resume: bool) -> R<String> {
        self.link = None;
        let config = SessionConfig::default();
        let cache = Cache::new(Some(crate::log::data_dir().join("spotify")), None, None, None).ok();
        let credentials = if resume {
            cache
                .as_ref()
                .and_then(|c| c.credentials())
                .ok_or("Nenhuma sessão salva do Spotify.")?
        } else {
            crate::log::line("login: aguardando o navegador");
            let oauth = OAuthClientBuilder::new(&config.client_id, REDIRECT, SCOPES.to_vec())
                .open_in_browser()
                .with_custom_message("Volte ao Fastify. Pode fechar esta aba.")
                .build()
                .map_err(|e| {
                    crate::log::line(&format!("login: oauth build {e}"));
                    "Não foi possível iniciar o login. Feche a versão antiga e tente de novo."
                })?
                .get_access_token()
                .map_err(|e| {
                    crate::log::line(&format!("login: token {e}"));
                    "Login cancelado ou recusado pelo Spotify."
                })?;
            crate::log::line("login: token recebido");
            self.access = oauth.access_token.clone();
            self.expiry = oauth.expires_at.checked_sub(Duration::from_secs(60)).unwrap_or_else(Instant::now);
            save_refresh(&oauth.refresh_token);
            Credentials::with_access_token(oauth.access_token)
        };
        let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
        let (out, ctx, live) = (self.out.clone(), self.ctx.clone(), self.live.clone());
        let (account, spirc) = rt
            .block_on(async {
                // Session::new exige um runtime tokio ativo.
                let account = Account::new(config, cache);
                let mixer: Arc<dyn Mixer> = Arc::new(SoftMixer::open(MixerConfig::default())?);
                let backend = audio_backend::find(None).ok_or("Nenhuma saída de áudio disponível.")
                    .map_err(librespot_core::Error::unavailable)?;
                let player = Player::new(
                    PlayerConfig::default(),
                    account.clone(),
                    mixer.get_soft_volume(),
                    move || Box::new(FxSink(backend(None, AudioFormat::default()), crate::dsp::Eq::new(44100, 2))),
                );
                // O estado de reprodução vem dos eventos do player, sem consultar a Web API.
                let mut events = player.get_player_event_channel();
                {
                    let (acct, out, ctx, live) = (account.clone(), out.clone(), ctx.clone(), live.clone());
                    tokio::spawn(async move {
                        let mut current: Option<(SpotifyUri, Track)> = None;
                        while let Some(ev) = events.recv().await {
                            let (uri, pos, playing) = match ev {
                                PlayerEvent::Playing { track_id, position_ms, .. } => (track_id, position_ms, true),
                                PlayerEvent::Paused { track_id, position_ms, .. } => (track_id, position_ms, false),
                                _ => continue,
                            };
                            if current.as_ref().is_none_or(|(u, _)| *u != uri) {
                                match crate::session_reads::now(&acct, &uri).await {
                                    Some(t) => current = Some((uri.clone(), t)),
                                    None => continue,
                                }
                            }
                            let Some((_, t)) = current.clone() else { continue };
                            *live.lock().unwrap() = Some((t.clone(), pos as u64, playing, Instant::now()));
                            if out.send(Ok(Reply::State(Some((t, pos as u64, playing))))).is_err() {
                                break;
                            }
                            ctx.request_repaint()
                        }
                    });
                }
                let connect = ConnectConfig {
                    name: "Fastify".into(),
                    device_type: DeviceType::Computer,
                    ..ConnectConfig::default()
                };
                let (spirc, task) = Spirc::new(
                    connect,
                    account.clone(),
                    credentials,
                    player,
                    mixer,
                )
                .await?;
                tokio::spawn(task);
                Ok::<_, librespot_core::Error>((account, spirc))
            })
            .map_err(|e| {
                crate::log::line(&format!("spirc: {e}"));
                if resume {
                    // A sessão salva não vale mais: um novo login resolve.
                    let _ = std::fs::remove_file(crate::log::data_dir().join("spotify").join("credentials.json"));
                    "A sessão salva do Spotify expirou. Entre novamente.".to_owned()
                } else {
                    format!("Falha ao registrar o dispositivo Fastify: {e}")
                }
            })?;
        crate::log::line("spirc: dispositivo registrado");
        let device = account.device_id().to_owned();
        self.own = device.clone();
        *self.live.lock().unwrap() = None;
        self.link = Some(Link { rt, account, spirc });
        if resume {
            self.access.clear();
            self.expiry = Instant::now();
        }
        Ok(device)
    }
    /// A transcrição do próprio Spotify; `None` leva o app a tentar o LRCLIB.
    fn spotify_lyrics(&self, t: &Track) -> Option<crate::lyrics::Lyrics> {
        let link = self.link.as_ref()?;
        let id = t.uri.strip_prefix("spotify:track:")?;
        let query = "format=json&vocalRemoval=false&market=from_token";
        let cover = t.cover.rsplit('/').next().filter(|c| c.len() == 40);
        // O pedido nomeia a capa do álbum. A API lista tamanhos com prefixos diferentes,
        // então tenta o tamanho recebido, o de 640 px e, por fim, sem capa.
        let mut endpoints = vec![];
        if let Some(c) = cover {
            endpoints.push(c.to_owned());
            if let Some(rest) = c.strip_prefix("ab67616d00001e02") {
                endpoints.push(format!("ab67616d0000b273{rest}"))
            }
        }
        let mut paths: Vec<String> = endpoints
            .iter()
            .map(|c| format!("/color-lyrics/v2/track/{id}/image/spotify:image:{c}?{query}"))
            .collect();
        paths.push(format!("/color-lyrics/v2/track/{id}?{query}"));
        for path in paths {
            let bytes = link
                .rt
                .block_on(link.account.spclient().request_as_json(&http::Method::GET, &path, None, None))
                .ok();
            if let Some(l) = bytes
                .and_then(|b| serde_json::from_slice::<V>(&b).ok())
                .and_then(|j| crate::lyrics::from_spotify(&j))
            {
                return Some(l);
            }
        }
        None
    }
    fn refresh(&mut self) -> R<()> {
        // Com Client ID próprio, a Web API usa a cota do app do usuário.
        if let Some((id, rt)) = web_client() {
            return match OAuthClientBuilder::new(&id, WEB_REDIRECT, WEB_SCOPES.to_vec())
                .build()
                .and_then(|c| c.refresh_token(&rt))
            {
                Ok(t) => {
                    self.access = t.access_token;
                    self.expiry = t.expires_at.checked_sub(Duration::from_secs(60)).unwrap_or_else(Instant::now);
                    if !t.refresh_token.is_empty() {
                        let _ = std::fs::write(web_paths().1, &t.refresh_token);
                    }
                    Ok(())
                }
                Err(e) => {
                    crate::log::line(&format!("token próprio: renovação falhou: {e}"));
                    Err("O acesso do seu Client ID expirou. Conecte de novo em Ajustes > Avançado.".into())
                }
            };
        }
        // O refresh token do login renova o token da Web API sem depender da sessão.
        if let Some(rt) = std::fs::read_to_string(refresh_path()).ok().filter(|t| !t.trim().is_empty()) {
            let client = SessionConfig::default().client_id;
            match OAuthClientBuilder::new(&client, REDIRECT, SCOPES.to_vec())
                .build()
                .and_then(|c| c.refresh_token(rt.trim()))
            {
                Ok(t) => {
                    self.access = t.access_token;
                    self.expiry = t.expires_at.checked_sub(Duration::from_secs(60)).unwrap_or_else(Instant::now);
                    if !t.refresh_token.is_empty() {
                        save_refresh(&t.refresh_token)
                    }
                    return Ok(());
                }
                Err(e) => crate::log::line(&format!("token: renovação falhou: {e}")),
            }
        }
        let link = self.link.as_ref().ok_or("Conecte o Spotify primeiro.")?;
        let token = link
            .rt
            .block_on(link.account.token_provider().get_token(&SCOPES.join(",")))
            .map_err(|_| "Sessão expirada. Conecte novamente.")?;
        self.access = token.access_token;
        self.expiry = Instant::now() + token.expires_in.saturating_sub(Duration::from_secs(60));
        Ok(())
    }
    /// Playlists e álbuns pela sessão, sem a cota da Web API. `None`: caminho não coberto.
    fn session_browse(&self, path: &str) -> Option<R<(Vec<Track>, bool)>> {
        let link = self.link.as_ref()?;
        let url = Url::parse(&format!("http://x/{path}")).ok()?;
        let get = |k: &str, d: usize| {
            url.query_pairs().find(|(a, _)| a == k).and_then(|(_, v)| v.parse().ok()).unwrap_or(d)
        };
        let (limit, offset) = (get("limit", 10), get("offset", 0));
        let segs: Vec<&str> = url.path_segments()?.collect();
        let account = &link.account;
        Some(match segs.as_slice() {
            ["me", "tracks"] => link.rt.block_on(crate::session_reads::liked(account, offset, limit)),
            ["me", "playlists"] => link.rt.block_on(crate::session_reads::playlists(account, offset, limit)),
            ["playlists", id, "items"] => {
                link.rt.block_on(crate::session_reads::playlist_items(account, id, offset, limit))
            }
            ["albums", id, "tracks"] => {
                link.rt.block_on(crate::session_reads::album_tracks(account, id, offset, limit))
            }
            _ => return None,
        })
    }
    /// Comandos para o dispositivo do próprio Fastify, direto no Spirc.
    fn ours(&self, device: &str) -> Option<&Link> {
        self.link.as_ref().filter(|_| device.is_empty() || device == self.own)
    }
    fn process(&mut self, job: Job) -> R<Reply> {
        use Job::*;
        if let Browse(key, path) = &job {
            if let Some(res) = self.session_browse(path) {
                match res {
                    Ok((list, next)) => return Ok(Reply::List(*key, list, next)),
                    Err(e) => crate::log::line(&format!("sessão {path}: {e}; usando a Web API")),
                }
            }
        }
        match &job {
            Status => {
                let live = self.live.lock().unwrap().clone();
                if let Some((t, pos, playing, at)) = live {
                    let pos = if playing { pos + at.elapsed().as_millis() as u64 } else { pos };
                    let pos = if t.ms > 0 { pos.min(t.ms) } else { pos };
                    return Ok(Reply::State(Some((t, pos, playing))));
                }
            }
            Control(path, device) => {
                if let Some(link) = self.ours(device) {
                    let done = match path.as_str() {
                        "pause" => link.spirc.pause(),
                        "play" => link.spirc.play(),
                        "next" => link.spirc.next(),
                        "previous" => link.spirc.prev(),
                        _ => Ok(()),
                    };
                    done.map_err(|e| format!("Falha ao controlar o Fastify: {e}"))?;
                    return Ok(Reply::Silent);
                }
            }
            Play(t, device, uris) => {
                if let Some(link) = self.ours(device) {
                    let options = LoadRequestOptions { start_playing: true, ..Default::default() };
                    let request = if t.context() {
                        LoadRequest::from_context_uri(t.uri.clone(), options)
                    } else {
                        LoadRequest::from_tracks(uris.clone(), options)
                    };
                    let _ = link.spirc.activate();
                    link.spirc.load(request).map_err(|e| format!("Falha ao iniciar a reprodução: {e}"))?;
                    return Ok(Reply::Silent);
                }
            }
            _ => (),
        }
        match job {
            Videos(key, q, api_key) => {
                let v: V = self
                    .http
                    .get("https://www.googleapis.com/youtube/v3/search")
                    .query("part", "snippet")
                    .query("type", "video")
                    .query("q", &q)
                    .query("maxResults", "5")
                    .query("regionCode", "BR")
                    .set("X-Goog-Api-Key", &api_key)
                    .call()
                    .map_err(|_| "Confira a chave e a cota da API do YouTube.")?
                    .into_json()
                    .map_err(|_| "Resposta inválida do YouTube")?;
                let videos = v["items"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|item| {
                        let id = item["id"]["videoId"].as_str()?;
                        Some(Track {
                            uri: format!("https://www.youtube.com/watch?v={id}"),
                            title: string(&item["snippet"]["title"]),
                            artist: string(&item["snippet"]["channelTitle"]),
                            ..Track::default()
                        })
                    })
                    .collect();
                return Ok(Reply::Videos(key, videos));
            }
            Lyrics(key, t) => return Ok(Reply::Lyrics(key, self.spotify_lyrics(&t))),
            WebLogin(id) => {
                crate::log::line("client id próprio: aguardando o navegador");
                let t = OAuthClientBuilder::new(&id, WEB_REDIRECT, WEB_SCOPES.to_vec())
                    .open_in_browser()
                    .with_custom_message("Client ID conectado. Volte ao Fastify e feche esta aba.")
                    .build()
                    .map_err(|_| "Não foi possível iniciar o login. Feche outro programa que use a porta 8989.")?
                    .get_access_token()
                    .map_err(|e| {
                        crate::log::line(&format!("client id próprio: {e}"));
                        format!("Login recusado. Confira o Client ID e se o app tem o endereço {WEB_REDIRECT} em Redirect URIs.")
                    })?;
                let (c, r) = web_paths();
                if let Some(dir) = c.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                std::fs::write(c, id.trim()).map_err(|e| e.to_string())?;
                std::fs::write(r, &t.refresh_token).map_err(|e| e.to_string())?;
                self.access = t.access_token;
                self.expiry = t.expires_at.checked_sub(Duration::from_secs(60)).unwrap_or_else(Instant::now);
                self.cache.clear();
                RETRY_AT.store(0, std::sync::atomic::Ordering::Relaxed);
                return Ok(Reply::WebConnected);
            }
            WebLogout => {
                let (c, r) = web_paths();
                let _ = std::fs::remove_file(c);
                let _ = std::fs::remove_file(r);
                self.access.clear();
                self.cache.clear();
                RETRY_AT.store(0, std::sync::atomic::Ordering::Relaxed);
                return Ok(Reply::WebRemoved);
            }
            Login => return Ok(Reply::Connected(self.connect(false)?)),
            Resume => return Ok(Reply::Connected(self.connect(true)?)),
            Logout => {
                if let Some(link) = self.link.take() {
                    let _ = link.spirc.shutdown();
                }
                self.access.clear();
                let _ = std::fs::remove_file(crate::log::data_dir().join("spotify").join("credentials.json"));
                let _ = std::fs::remove_file(refresh_path());
                return Ok(Reply::LoggedOut);
            }
            _ => (),
        }
        if self.link.is_none() {
            return Err("Conecte o Spotify primeiro.".into());
        }
        let wait = RETRY_AT.load(std::sync::atomic::Ordering::Relaxed).saturating_sub(unix());
        if wait > 0 {
            return Err(limit_message(wait));
        }
        if self.access.is_empty() || Instant::now() >= self.expiry {
            self.refresh()?
        }
        let base = "https://api.spotify.com/v1/";
        let auth = format!("Bearer {}", self.access);
        let get = |path: &str| -> R<V> {
            let res = self
                .http
                .get(&format!("{base}{path}"))
                .set("Authorization", &auth)
                .call()
                .map_err(error)?;
            if res.status() == 204 {
                return Ok(V::Null);
            }
            res.into_json()
                .map_err(|_| "Resposta inválida do Spotify".into())
        };
        match job {
            Browse(key, path) => {
                if let Some((at, list, next)) = self.cache.get(&path) {
                    if at.elapsed() < Duration::from_secs(120) && path != "me/player/queue" {
                        return Ok(Reply::List(key, list.clone(), *next));
                    }
                }
                let v = get(&path)?;
                let p = v
                    .get("tracks")
                    .filter(|x| x.is_object())
                    .or(v.get("artists").filter(|x| x.is_object()))
                    .unwrap_or(&v);
                let list: Vec<Track> = p
                    .get("items")
                    .or(p.get("queue"))
                    .or(v.get("tracks"))
                    .and_then(V::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(track)
                    .collect();
                let next = p["next"].is_string();
                self.cache.insert(path, (Instant::now(), list.clone(), next));
                Ok(Reply::List(key, list, next))
            }
            Devices => {
                let d = get("me/player/devices")?;
                Ok(Reply::Devices(
                    d["devices"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|v| v["is_restricted"] != true && v["id"].is_string())
                        .map(|v| (string(&v["id"]), string(&v["name"])))
                        .collect(),
                ))
            }
            Status => {
                let v = get("me/player")?;
                Ok(Reply::State(track(&v["item"]).map(|t| {
                    (
                        t,
                        v["progress_ms"].as_u64().unwrap_or(0),
                        v["is_playing"] == true,
                    )
                })))
            }
            Play(t, device, uris) => {
                let body = if t.context() {
                    json!({"context_uri":t.uri})
                } else {
                    json!({"uris":uris})
                };
                let mut req = self
                    .http
                    .put(&format!("{base}me/player/play"))
                    .set("Authorization", &auth);
                if !device.is_empty() {
                    req = req.query("device_id", &device)
                }
                req.send_json(body).map_err(error)?;
                Ok(Reply::Changed)
            }
            Enqueue(uri, device) => {
                let mut req = self
                    .http
                    .post(&format!("{base}me/player/queue"))
                    .set("Authorization", &auth)
                    .query("uri", &uri);
                if !device.is_empty() {
                    req = req.query("device_id", &device)
                }
                req.call().map_err(error)?;
                Ok(Reply::Queued)
            }
            AddToPlaylist(playlist, uri) => {
                self.http
                    .post(&format!("{base}playlists/{playlist}/tracks"))
                    .set("Authorization", &auth)
                    .send_json(json!({"uris":[uri]}))
                    .map_err(error)?;
                self.cache.clear();
                Ok(Reply::AddedToPlaylist)
            }
            Control(path, device) => {
                let method = if path == "next" || path == "previous" {
                    "POST"
                } else {
                    "PUT"
                };
                let mut req = self
                    .http
                    .request(method, &format!("{base}me/player/{path}"))
                    .set("Authorization", &auth);
                if !device.is_empty() {
                    req = req.query("device_id", &device)
                }
                req.call().map_err(error)?;
                Ok(Reply::Changed)
            }
            _ => unreachable!(),
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn client_id() {
        assert!(super::valid_client_id("0123456789abcdef0123456789ABCDEF"));
        assert!(!super::valid_client_id("curto"));
        assert!(!super::valid_client_id("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"));
    }
}
