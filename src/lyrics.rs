//! Letras da faixa atual. O Spotify é consultado primeiro, quando a sessão permite,
//! e o LRCLIB (https://lrclib.net, sem conta nem chave) serve de reserva.
//! A lógica de correspondência pela duração se inspira no Spotifast (MIT).
use serde_json::Value as V;
use std::time::Duration;

/// Uma versão com duração mais distante que isso é outra gravação.
const MAX_DRIFT_SECS: f64 = 30.0;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub at_ms: Option<u64>,
    pub text: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lyrics {
    pub lines: Vec<Line>,
    pub synced: bool,
    pub instrumental: bool,
}
impl Lyrics {
    /// A linha cantada em `ms`; `None` antes da primeira ou sem sincronização.
    pub fn active(&self, ms: u64) -> Option<usize> {
        if !self.synced {
            return None;
        }
        self.lines
            .partition_point(|l| l.at_ms.is_some_and(|at| at <= ms))
            .checked_sub(1)
    }
}
fn plain(text: &str) -> Vec<Line> {
    text.lines()
        .map(|l| Line { at_ms: None, text: l.trim().into() })
        .collect()
}
/// Lê o formato LRC: `[mm:ss.xx] texto`, com várias marcas por linha.
pub fn parse_lrc(text: &str) -> Vec<Line> {
    let mut out = vec![];
    for raw in text.lines() {
        let mut rest = raw.trim();
        let mut stamps = vec![];
        while let Some(tail) = rest.strip_prefix('[') {
            let Some((tag, after)) = tail.split_once(']') else { break };
            let Some((m, s)) = tag.split_once(':') else { break };
            let (Ok(m), Ok(s)) = (m.parse::<u64>(), s.parse::<f64>()) else { break };
            stamps.push(m * 60_000 + (s * 1000.0).round() as u64);
            rest = after.trim_start();
        }
        for at in stamps {
            out.push(Line { at_ms: Some(at), text: rest.trim().into() })
        }
    }
    out.sort_by_key(|l| l.at_ms);
    out
}
fn from_lrclib(v: &V) -> Option<Lyrics> {
    if v["instrumental"] == true {
        return Some(Lyrics { instrumental: true, ..Lyrics::default() });
    }
    if let Some(t) = v["syncedLyrics"].as_str().filter(|t| !t.trim().is_empty()) {
        let lines = parse_lrc(t);
        if !lines.is_empty() {
            return Some(Lyrics { lines, synced: true, instrumental: false });
        }
    }
    let t = v["plainLyrics"].as_str().filter(|t| !t.trim().is_empty())?;
    Some(Lyrics { lines: plain(t), synced: false, instrumental: false })
}
/// Resposta `color-lyrics` do Spotify.
pub fn from_spotify(json: &V) -> Option<Lyrics> {
    let lyrics = json.get("lyrics")?;
    let synced = lyrics["syncType"] == "LINE_SYNCED";
    let lines: Vec<Line> = lyrics["lines"]
        .as_array()?
        .iter()
        .filter_map(|l| {
            let text = l["words"].as_str()?.trim();
            if text.is_empty() || text == "\u{266a}" {
                return None;
            }
            let at = &l["startTimeMs"];
            let at_ms = at
                .as_str()
                .and_then(|s| s.parse().ok())
                .or_else(|| at.as_u64())
                .filter(|_| synced);
            Some(Line { at_ms, text: text.into() })
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    let synced = synced && lines.iter().all(|l| l.at_ms.is_some());
    Some(Lyrics { lines, synced, instrumental: false })
}
fn get(path: &str, query: &[(&str, &str)]) -> Result<Option<V>, String> {
    let mut req = ureq::get(&format!("https://lrclib.net/api/{path}"))
        .timeout(Duration::from_secs(12))
        .set("User-Agent", "Fastify (https://github.com/arthurbritol/Fastify)");
    for (k, v) in query {
        req = req.query(k, v)
    }
    match req.call() {
        Ok(r) => r.into_json().map(Some).map_err(|_| "Resposta inválida do LRCLIB".into()),
        Err(ureq::Error::Status(404, _)) => Ok(None),
        Err(_) => Err("Não foi possível consultar o LRCLIB.".into()),
    }
}
/// A letra do LRCLIB: busca exata e, se falhar, a melhor da pesquisa pela duração.
pub fn lrclib(artist: &str, title: &str, album: &str, secs: u64) -> Result<Option<Lyrics>, String> {
    let secs_text = secs.to_string();
    let mut exact = vec![("artist_name", artist), ("track_name", title)];
    if !album.is_empty() {
        exact.push(("album_name", album))
    }
    if secs > 0 {
        exact.push(("duration", &secs_text))
    }
    if let Some(l) = get("get", &exact)?.as_ref().and_then(from_lrclib) {
        return Ok(Some(l));
    }
    let found = get("search", &[("track_name", title), ("artist_name", artist)])?;
    let best = found
        .as_ref()
        .and_then(V::as_array)
        .into_iter()
        .flatten()
        .filter(|c| from_lrclib(c).is_some())
        .filter(|c| secs == 0 || (c["duration"].as_f64().unwrap_or(0.) - secs as f64).abs() <= MAX_DRIFT_SECS)
        .min_by(|a, b| {
            let d = |c: &V| (c["duration"].as_f64().unwrap_or(0.) - secs as f64).abs();
            // Letras sincronizadas primeiro, depois a duração mais próxima.
            let s = |c: &V| c["syncedLyrics"].as_str().is_none_or(|t| t.is_empty());
            (s(a), d(a)).partial_cmp(&(s(b), d(b))).unwrap()
        });
    Ok(best.and_then(from_lrclib))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lrc() {
        let l = parse_lrc("[ti:x]\n[00:01.50] Olá\n[01:02.00][00:30.25]Mundo\n");
        assert_eq!(l.len(), 3);
        assert_eq!(l[0], Line { at_ms: Some(1500), text: "Olá".into() });
        assert_eq!(l[1].at_ms, Some(30250));
        let ly = Lyrics { lines: l, synced: true, instrumental: false };
        assert_eq!(ly.active(1000), None);
        assert_eq!(ly.active(2000), Some(0));
        assert_eq!(ly.active(40000), Some(1));
    }
    #[test]
    fn spotify() {
        let j = serde_json::json!({"lyrics":{"syncType":"LINE_SYNCED","lines":[
            {"startTimeMs":"1000","words":"Oi"},{"startTimeMs":"2000","words":"♪"},{"startTimeMs":"3000","words":"Tchau"}]}});
        let l = from_spotify(&j).unwrap();
        assert!(l.synced);
        assert_eq!(l.lines.len(), 2);
        assert_eq!(l.active(3500), Some(1));
        let u = serde_json::json!({"lyrics":{"syncType":"UNSYNCED","lines":[{"startTimeMs":"0","words":"Oi"}]}});
        assert!(!from_spotify(&u).unwrap().synced);
    }
}
