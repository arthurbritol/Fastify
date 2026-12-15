//! Spotify Connect. All HTTP and OAuth work stays off the UI thread.
use crate::Track;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc::*,
    thread,
    time::{Duration, Instant},
};
use url::Url;

pub const CALLBACK: &str = "http://127.0.0.1:43821/callback";
type R<T> = Result<T, String>;
pub enum Job {
    Login(String),
    Logout,
    Devices,
    Status,
    Browse(u64, String),
    Videos(u64, String, String),
    Play(Track, String, Vec<String>),
    Control(String, String),
}
pub enum Reply {
    Connected,
    Videos(u64, Vec<Track>),
    List(u64, Vec<Track>, bool),
    Devices(Vec<(String, String)>),
    State(Option<(Track, u64, bool)>),
    Changed,
    LoggedOut,
}
pub fn worker(ctx: eframe::egui::Context) -> (Sender<Job>, Receiver<R<Reply>>) {
    let (tx, rx) = channel();
    let (out, events) = channel();
    thread::spawn(move || {
        let mut api = Session {
            http: ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(15))
                .redirects(0)
                .build(),
            id: String::new(),
            access: String::new(),
            refresh: String::new(),
            expiry: Instant::now(),
        };
        for job in rx {
            let result = api.process(job);
            if out.send(result).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    });
    (tx, events)
}
fn error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) => "Sessão expirada. Conecte novamente.",
        ureq::Error::Status(403, _) => {
            "Spotify negou o acesso. Confira o plano Premium e as permissões do app."
        }
        ureq::Error::Status(404, _) => {
            "Dispositivo ou conteúdo indisponível. Abra o Spotify no aparelho e atualize."
        }
        ureq::Error::Status(429, _) => "Limite do Spotify. Aguarde antes de tentar novamente.",
        ureq::Error::Status(code, _) => {
            return format!("Spotify {code}. Confira a conta, o app e a faixa selecionada.")
        }
        _ => "Falha de conexão com o Spotify.",
    }
    .into()
}
fn token() -> String {
    B64.encode(rand::random::<[u8; 32]>())
}
fn authorize(id: &str, verifier: &str) -> R<String> {
    let socket = TcpListener::bind("127.0.0.1:43821")
        .map_err(|_| "Porta 43821 ocupada. Feche a versão antiga.")?;
    socket
        .set_nonblocking(true)
        .map_err(|_| "Falha na conexão local")?;
    let state = token();
    let mut url = Url::parse("https://accounts.spotify.com/authorize").unwrap();
    url.query_pairs_mut().extend_pairs([
 ("client_id",id),("redirect_uri",CALLBACK),("response_type","code"),("state",&state),
 ("code_challenge_method","S256"),("code_challenge",&B64.encode(Sha256::digest(verifier.as_bytes()))),
 ("scope","user-read-playback-state user-modify-playback-state playlist-read-private playlist-read-collaborative user-library-read")]);
    webbrowser::open(url.as_str()).map_err(|_| "Não foi possível abrir o navegador")?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(120) {
        let Ok((mut conn, _)) = socket.accept() else {
            thread::sleep(Duration::from_millis(100));
            continue;
        };
        let _ = conn.set_read_timeout(Some(Duration::from_secs(2)));
        let mut bytes = [0; 8192];
        let n = conn.read(&mut bytes).unwrap_or_default();
        let req = String::from_utf8_lossy(&bytes[..n]);
        let Some(path) = req
            .strip_prefix("GET ")
            .and_then(|r| r.split_whitespace().next())
            .filter(|p| p.starts_with("/callback?"))
        else {
            continue;
        };
        let Ok(u) = Url::parse(&format!("http://127.0.0.1:43821{path}")) else {
            continue;
        };
        let get = |k: &str| {
            u.query_pairs()
                .find(|(a, _)| a == k)
                .map(|(_, b)| b.into_owned())
        };
        if get("state").as_deref() != Some(state.as_str()) {
            continue;
        }
        let _=conn.write_all(b"HTTP/1.1 200 OK\r\nCache-Control: no-store\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\nVolte ao Fastify. Pode fechar esta aba.");
        return get("code").ok_or_else(|| "Autorização cancelada".into());
    }
    Err("Autorização expirou. Tente novamente.".into())
}
struct Session {
    http: ureq::Agent,
    id: String,
    access: String,
    refresh: String,
    expiry: Instant,
}
fn string(v: &V) -> String {
    v.as_str().unwrap_or("").into()
}
pub fn track(v: &V) -> Option<Track> {
    let t = v.get("item").or(v.get("track")).unwrap_or(v);
    let uri = string(&t["uri"]);
    let playlist = uri.starts_with("spotify:playlist:");
    if !playlist && !uri.starts_with("spotify:track:") {
        return None;
    }
    let mut artist = t["artists"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|a| string(&a["name"]))
        .collect::<Vec<_>>()
        .join(", ");
    if playlist {
        artist = string(&t["owner"]["display_name"])
    }
    Some(Track {
        title: string(&t["name"]),
        artist,
        uri,
        ms: t["duration_ms"].as_u64().unwrap_or(0),
        blocked: t["is_playable"] == false || !t["restrictions"]["reason"].is_null(),
    })
}
impl Session {
    fn exchange(&mut self, form: &[(&str, &str)]) -> R<()> {
        let mut fields = form.to_vec();
        fields.push(("client_id", self.id.as_str()));
        let v: V = self
            .http
            .post("https://accounts.spotify.com/api/token")
            .send_form(&fields)
            .map_err(error)?
            .into_json()
            .map_err(|_| "Resposta de login inválida")?;
        self.access = string(&v["access_token"]);
        if self.access.is_empty() {
            return Err("Sem autorização".into());
        }
        if let Some(r) = v["refresh_token"].as_str() {
            self.refresh = r.into()
        }
        self.expiry = Instant::now()
            + Duration::from_secs(v["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60));
        Ok(())
    }
    fn process(&mut self, job: Job) -> R<Reply> {
        use Job::*;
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
            Login(id) => {
                let verifier = token();
                let code = authorize(&id, &verifier)?;
                self.id = id;
                self.refresh.clear();
                self.exchange(&[
                    ("grant_type", "authorization_code"),
                    ("code", &code),
                    ("code_verifier", &verifier),
                    ("redirect_uri", CALLBACK),
                ])?;
                return Ok(Reply::Connected);
            }
            Logout => {
                self.access.clear();
                self.refresh.clear();
                return Ok(Reply::LoggedOut);
            }
            _ => (),
        }
        if self.access.is_empty() {
            return Err("Conecte o Spotify primeiro.".into());
        }
        if Instant::now() >= self.expiry {
            let r = self.refresh.clone();
            self.exchange(&[("grant_type", "refresh_token"), ("refresh_token", &r)])?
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
                let v = get(&path)?;
                let p = v.get("tracks").filter(|x| x.is_object()).unwrap_or(&v);
                let list = p
                    .get("items")
                    .or(p.get("queue"))
                    .and_then(V::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(track)
                    .collect();
                Ok(Reply::List(key, list, p["next"].is_string()))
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
                let body = if t.playlist() {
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
