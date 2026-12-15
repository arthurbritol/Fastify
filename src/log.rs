//! Registro simples em `%LOCALAPPDATA%\Fastify\fastify.log`, para diagnosticar falhas.
use std::{
    io::Write,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn data_dir() -> PathBuf {
    let dir = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Fastify");
    let _ = std::fs::create_dir_all(&dir);
    dir
}
pub fn path() -> PathBuf {
    data_dir().join("fastify.log")
}
/// Acrescenta uma linha; o arquivo é recomeçado quando passa de 512 KB.
pub fn line(msg: &str) {
    let p = path();
    if std::fs::metadata(&p).is_ok_and(|m| m.len() > 512 * 1024) {
        let _ = std::fs::rename(&p, p.with_extension("old"));
    }
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}
/// Todo panic em qualquer thread vai para o registro, com a pilha de chamadas.
pub fn install_panic_hook() {
    line(&format!("START versão {}", env!("CARGO_PKG_VERSION")));
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        line(&format!(
            "PANIC thread={} {info}\n{}",
            thread.name().unwrap_or("?"),
            std::backtrace::Backtrace::force_capture()
        ));
        previous(info)
    }));
}
/// A mensagem do último panic, se a execução anterior terminou nele.
pub fn last_crash() -> Option<String> {
    crash_in(&std::fs::read_to_string(path()).ok()?)
}
fn crash_in(text: &str) -> Option<String> {
    // O registro tem uma linha START por execução; o que vem antes do último START
    // pertence à execução anterior.
    let current = text.rfind("] START")?;
    let before = &text[..current];
    let previous = before.rfind("] START").unwrap_or(0);
    let run = &before[previous..];
    let panic = run.find("] PANIC")?;
    run[panic..].lines().next().map(|l| l.trim_start_matches("] ").chars().take(160).collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crash_of_the_previous_run() {
        let log = "[1] START a\n[2] PANIC thread=x boom\nstack\n[3] START b\n";
        assert_eq!(crash_in(log).as_deref(), Some("PANIC thread=x boom"));
        assert_eq!(crash_in("[1] START a\n[2] PANIC thread=x boom\n[3] START b\n[4] spotify ok\n[5] START c\n"), None);
        assert_eq!(crash_in("[1] START a\n"), None);
    }
}
