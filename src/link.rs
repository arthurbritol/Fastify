//! Converte links do YouTube e do SoundCloud em arquivos de áudio locais com o yt-dlp.
//! O yt-dlp é baixado do GitHub oficial na primeira vez, com verificação SHA-256.
#[cfg(windows)]
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    process::{Command, Stdio},
};
use url::Url;

#[cfg(windows)]
const BIN: &str = "yt-dlp.exe";
#[cfg(not(windows))]
const BIN: &str = "yt-dlp";
#[cfg(windows)]
const RELEASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/";

pub struct Fetched {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub cover: String,
}
/// Links de vídeo ou faixa que podem virar áudio. Páginas de busca continuam no navegador.
pub fn fetchable(raw: &str) -> bool {
    let Ok(u) = Url::parse(raw) else { return false };
    let Some(host) = u.host_str() else { return false };
    let is = |h: &str| host == h || host.ends_with(&format!(".{h}"));
    u.scheme() == "https"
        && ((is("youtube.com") && (u.path() == "/watch" || u.path().starts_with("/shorts/")))
            || host == "youtu.be"
            || (is("soundcloud.com") && u.path().trim_matches('/').contains('/')))
}
fn dir(name: &str) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Fastify").join(name)
}
#[cfg(windows)]
fn get(url: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut bytes = vec![];
    ureq::get(url)
        .timeout(std::time::Duration::from_secs(120))
        .call()
        .map_err(|_| "Não foi possível baixar o conversor de áudio (yt-dlp) do GitHub.")?
        .into_reader()
        .take(80 << 20)
        .read_to_end(&mut bytes)
        .map_err(|_| "Download do conversor interrompido.")?;
    Ok(bytes)
}
fn tool() -> Result<PathBuf, String> {
    let folder = dir("tools");
    let path = folder.join(BIN);
    if path.exists() {
        return Ok(path);
    }
    #[cfg(not(windows))]
    return Ok(PathBuf::from(BIN));
    #[cfg(windows)]
    {
        let exe = get(&format!("{RELEASE}{BIN}"))?;
        let sums = String::from_utf8_lossy(&get(&format!("{RELEASE}SHA2-256SUMS"))?).into_owned();
        let hash: String = Sha256::digest(&exe).iter().map(|b| format!("{b:02x}")).collect();
        let listed = sums
            .lines()
            .filter_map(|l| l.split_once(' '))
            .any(|(h, n)| n.trim().trim_start_matches('*') == BIN && h == hash);
        if !listed {
            return Err("O conversor baixado não confere com o SHA-256 publicado.".into());
        }
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let part = folder.join("yt-dlp.part");
        std::fs::write(&part, exe).map_err(|e| e.to_string())?;
        std::fs::rename(&part, &path).map_err(|e| e.to_string())?;
        Ok(path)
    }
}
pub fn fetch(url: &str) -> Result<Fetched, String> {
    if !fetchable(url) {
        return Err("Link não suportado.".into());
    }
    let out = dir("links");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    // As conversões ficam guardadas para tocar de novo sem baixar. Só passando de 2 GB
    // os arquivos mais antigos são removidos.
    let mut files: Vec<_> = std::fs::read_dir(&out)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|f| {
            let m = f.metadata().ok()?;
            Some((m.modified().ok()?, m.len(), f.path()))
        })
        .collect();
    files.sort();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    for (_, size, path) in files {
        if total <= 2 << 30 {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            total -= size
        }
    }
    let mut cmd = Command::new(tool()?);
    cmd.args(["--no-playlist", "--no-progress", "--no-warnings", "--no-simulate"])
        .args(["--socket-timeout", "20"])
        // O Rodio decodifica M4A (AAC), MP3, OGG Vorbis, FLAC e WAV.
        .args(["-f", "bestaudio[ext=m4a]/bestaudio[ext=mp3]/bestaudio[ext=ogg]"])
        .args(["-o", &format!("{}/%(id)s.%(ext)s", out.display())])
        .args(["--print", "%(uploader)s\t%(title)s\t%(id)s\t%(thumbnail)s", "--print", "after_move:filepath"])
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
    let res = cmd
        .output()
        .map_err(|_| "Não foi possível executar o conversor de áudio.")?;
    let text = String::from_utf8_lossy(&res.stdout);
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let (info, path) = (lines.next(), lines.next());
    match (res.status.success(), info, path) {
        (true, Some(info), Some(path)) if std::path::Path::new(path.trim()).exists() => {
            let mut f = info.split('\t');
            let (artist, title) = (f.next().unwrap_or("Link"), f.next().unwrap_or(info));
            let (id, thumb) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
            let cover = if url.contains("soundcloud.com") {
                thumb.to_owned()
            } else {
                format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg")
            };
            // O áudio do YouTube vem em MP4 fragmentado, que o player não lê: vira AAC puro.
            let mut path = PathBuf::from(path.trim());
            if matches!(path.extension().and_then(|e| e.to_str()), Some("m4a" | "mp4")) {
                let ready = path.with_extension("aac");
                if ready.exists() {
                    path = ready
                } else if let Some(converted) = crate::fmp4::to_adts(&path)? {
                    path = converted
                }
            }
            Ok(Fetched {
                cover: if cover.starts_with("https://") { cover } else { String::new() },
                path,
                title: title.trim().into(),
                artist: artist.trim().into(),
            })
        }
        _ => {
            let err = String::from_utf8_lossy(&res.stderr);
            let last = err.lines().rev().find(|l| l.contains("ERROR")).unwrap_or("");
            Err(format!("Não foi possível converter o link em áudio. {}", last.trim()))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links() {
        assert!(fetchable("https://www.youtube.com/watch?v=abc"));
        assert!(fetchable("https://youtu.be/abc"));
        assert!(fetchable("https://soundcloud.com/artista/faixa"));
        assert!(!fetchable("https://www.youtube.com/results?search_query=x"));
        assert!(!fetchable("https://soundcloud.com/search?q=x"));
        assert!(!fetchable("http://youtu.be/abc"));
        assert!(!fetchable("https://youtube.com.evil.example/watch?v=1"));
    }
}
