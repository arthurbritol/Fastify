//! Capas: baixadas em segundo plano, reduzidas e guardadas como texturas.
use eframe::egui::{
    epaint::RectShape, Color32, ColorImage, Context, Painter, Rect, TextureHandle, TextureOptions,
};
use std::{
    collections::HashMap,
    io::Read,
    sync::{
        mpsc::{channel, Receiver, Sender},
        Arc, Mutex,
    },
    time::Duration,
};

enum State {
    Loading,
    Ready(TextureHandle),
    Failed,
}
pub struct Covers {
    cache: HashMap<String, State>,
    want: Sender<String>,
    got: Receiver<(String, Option<ColorImage>)>,
}
fn load(url: &str) -> Option<ColorImage> {
    let mut bytes = vec![];
    ureq::get(url)
        .timeout(Duration::from_secs(15))
        .call()
        .ok()?
        .into_reader()
        .take(8 << 20)
        .read_to_end(&mut bytes)
        .ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    // Uma capa de 200 px basta para a maior área em que ela aparece.
    let img = img.thumbnail(200, 200).to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_raw(),
    ))
}
impl Covers {
    pub fn new(ctx: &Context) -> Self {
        let (want, queue) = channel::<String>();
        let (done, got) = channel();
        let queue = Arc::new(Mutex::new(queue));
        for _ in 0..3 {
            let (queue, done, ctx) = (queue.clone(), done.clone(), ctx.clone());
            std::thread::spawn(move || loop {
                let Ok(url) = queue.lock().unwrap().recv() else { break };
                if done.send((url.clone(), load(&url))).is_err() {
                    break;
                }
                ctx.request_repaint()
            });
        }
        Self { cache: HashMap::new(), want, got }
    }
    pub fn poll(&mut self, ctx: &Context) {
        while let Ok((url, img)) = self.got.try_recv() {
            let state = match img {
                Some(i) => State::Ready(ctx.load_texture(&url, i, TextureOptions::LINEAR)),
                None => State::Failed,
            };
            self.cache.insert(url, state);
        }
    }
    /// Desenha a capa quadrada centralizada; devolve false se ainda não há imagem.
    pub fn draw(&mut self, p: &Painter, url: &str, rect: Rect, radius: u8) -> bool {
        if !url.starts_with("https://") {
            return false;
        }
        match self.cache.get(url) {
            Some(State::Ready(tex)) => {
                let size = tex.size_vec2();
                let side = size.x.min(size.y);
                let (mx, my) = ((size.x - side) / 2. / size.x, (size.y - side) / 2. / size.y);
                let uv = Rect::from_min_max(
                    eframe::egui::pos2(mx, my),
                    eframe::egui::pos2(1. - mx, 1. - my),
                );
                p.add(RectShape::filled(rect, radius, Color32::WHITE).with_texture(tex.id(), uv));
                true
            }
            Some(_) => false,
            None => {
                self.cache.insert(url.into(), State::Loading);
                let _ = self.want.send(url.into());
                false
            }
        }
    }
}
