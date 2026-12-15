//! Integração com o Windows: ícone na bandeja, teclas de mídia e início com o sistema.
//! Fora do Windows o módulo não faz nada.
use eframe::egui::Context;
use std::sync::mpsc::Receiver;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Cmd {
    Toggle,
    Next,
    Prev,
    Show,
    Quit,
}
pub struct Desktop {
    pub rx: Receiver<Cmd>,
    #[cfg(windows)]
    _tray: tray_icon::TrayIcon,
    #[cfg(windows)]
    _keys: global_hotkey::GlobalHotKeyManager,
}
#[cfg(not(windows))]
pub fn start(_: &Context) -> Option<Desktop> {
    None
}
#[cfg(not(windows))]
pub fn autostart(_: bool) {}

/// Ícone da bandeja: as barras do logotipo, desenhadas em 32 x 32.
#[cfg(windows)]
fn icon() -> tray_icon::Icon {
    let mut px = vec![0u8; 32 * 32 * 4];
    for (n, (x0, h)) in [(5usize, 12usize), (12, 24), (19, 18), (26, 8)].into_iter().enumerate() {
        let _ = n;
        for y in (16 - h / 2)..(16 + h / 2) {
            for x in x0..x0 + 4 {
                let i = (y * 32 + x) * 4;
                px[i..i + 4].copy_from_slice(&[0x7a, 0xe3, 0xca, 0xff]);
            }
        }
    }
    tray_icon::Icon::from_rgba(px, 32, 32).expect("ícone da bandeja")
}
#[cfg(windows)]
pub fn start(ctx: &Context) -> Option<Desktop> {
    use global_hotkey::{
        hotkey::{Code, HotKey},
        GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    };
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let menu = Menu::new();
    let items = [
        ("Abrir o Fastify", Cmd::Show),
        ("Tocar ou pausar", Cmd::Toggle),
        ("Próxima", Cmd::Next),
        ("Anterior", Cmd::Prev),
    ];
    let mut ids = vec![];
    for (name, cmd) in items {
        let item = MenuItem::new(name, true, None);
        let _ = menu.append(&item);
        ids.push((item.id().clone(), cmd));
    }
    let _ = menu.append(&PredefinedMenuItem::separator());
    let quit = MenuItem::new("Sair", true, None);
    let _ = menu.append(&quit);
    ids.push((quit.id().clone(), Cmd::Quit));
    let (t, c) = (tx.clone(), ctx.clone());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if let Some((_, cmd)) = ids.iter().find(|(id, _)| *id == e.id) {
            let _ = t.send(*cmd);
            c.request_repaint()
        }
    }));
    let (t, c) = (tx.clone(), ctx.clone());
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            let _ = t.send(Cmd::Show);
            c.request_repaint()
        }
    }));
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Fastify")
        .with_icon(icon())
        .build()
        .ok()?;
    let keys = GlobalHotKeyManager::new().ok()?;
    let map = [
        (HotKey::new(None, Code::MediaPlayPause), Cmd::Toggle),
        (HotKey::new(None, Code::MediaTrackNext), Cmd::Next),
        (HotKey::new(None, Code::MediaTrackPrevious), Cmd::Prev),
    ];
    let mut ids = vec![];
    for (key, cmd) in map {
        // Outro app pode já ter reservado a tecla; as demais continuam valendo.
        if keys.register(key).is_ok() {
            ids.push((key.id(), cmd))
        }
    }
    let c = ctx.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            if let Some((_, cmd)) = ids.iter().find(|(id, _)| *id == e.id) {
                let _ = tx.send(*cmd);
                c.request_repaint()
            }
        }
    }));
    Some(Desktop { rx, _tray: tray, _keys: keys })
}
/// Liga ou desliga o início com o Windows na chave Run do usuário.
#[cfg(windows)]
pub fn autostart(on: bool) {
    use std::os::windows::process::CommandExt;
    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let mut cmd = std::process::Command::new("reg");
    if on {
        let Ok(exe) = std::env::current_exe() else { return };
        cmd.args(["add", KEY, "/v", "Fastify", "/t", "REG_SZ", "/f", "/d"])
            .arg(format!("\"{}\" --minimizado", exe.display()));
    } else {
        cmd.args(["delete", KEY, "/v", "Fastify", "/f"]);
    }
    let _ = cmd.creation_flags(0x0800_0000).status();
}
