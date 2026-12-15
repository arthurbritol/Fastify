//! Equalizador de 10 bandas e captura de amostras para o visualizador.
//! O mesmo processamento vale para o áudio local (Rodio) e para o Spotify (librespot).
use std::sync::{
    atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed},
    Mutex,
};

pub const BANDS: [f64; 10] = [31., 62., 125., 250., 500., 1000., 2000., 4000., 8000., 16000.];
pub const PRESETS: [(&str, [i32; 10]); 6] = [
    ("Plano", [0; 10]),
    ("Graves", [6, 5, 4, 2, 0, 0, 0, 0, 0, 0]),
    ("Agudos", [0, 0, 0, 0, 0, 1, 3, 5, 6, 6]),
    ("Vocal", [-2, -1, 0, 2, 4, 4, 3, 1, 0, -1]),
    ("Rock", [5, 4, 2, -1, -2, -1, 2, 4, 5, 5]),
    ("Eletrônica", [6, 5, 2, 0, -2, 2, 1, 2, 5, 6]),
];
const TAP_LEN: usize = 4096;
/// Décimos de dB por banda, de -120 a 120.
pub static GAINS: [AtomicI32; 10] = [const { AtomicI32::new(0) }; 10];
pub static ENABLED: AtomicBool = AtomicBool::new(false);
static VERSION: AtomicU32 = AtomicU32::new(1);
static TAP: Mutex<Vec<f32>> = Mutex::new(Vec::new());
static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn now_ms() -> u64 {
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1
}
/// Há áudio do próprio Fastify passando agora.
pub fn fresh() -> bool {
    let last = LAST.load(Relaxed);
    last != 0 && now_ms().saturating_sub(last) < 600
}

pub fn set_gain(band: usize, db: f32) {
    GAINS[band].store((db.clamp(-12., 12.) * 10.).round() as i32, Relaxed);
    VERSION.fetch_add(1, Relaxed);
}
pub fn gain(band: usize) -> f32 {
    GAINS[band].load(Relaxed) as f32 / 10.
}
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Relaxed);
    VERSION.fetch_add(1, Relaxed);
}
pub fn enabled() -> bool {
    ENABLED.load(Relaxed)
}
/// "1;0,0,3,..." para guardar no banco.
pub fn save() -> String {
    let g: Vec<String> = (0..10).map(|i| GAINS[i].load(Relaxed).to_string()).collect();
    format!("{};{}", enabled() as u8, g.join(","))
}
pub fn load(s: &str) {
    let Some((on, gains)) = s.split_once(';') else { return };
    for (i, g) in gains.split(',').take(10).enumerate() {
        if let Ok(g) = g.parse::<i32>() {
            GAINS[i].store(g.clamp(-120, 120), Relaxed)
        }
    }
    set_enabled(on == "1")
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}
impl Biquad {
    /// Filtro de pico (RBJ) com Q de aproximadamente uma oitava.
    fn peaking(rate: f64, hz: f64, db: f64) -> Self {
        let a = 10f64.powf(db / 40.);
        let w = std::f64::consts::TAU * hz.min(rate * 0.45) / rate;
        let alpha = w.sin() / (2. * 1.41);
        let (cw, a0) = (w.cos(), 1. + alpha / a);
        Self {
            b: [(1. + alpha * a) / a0, -2. * cw / a0, (1. - alpha * a) / a0],
            a: [-2. * cw / a0, (1. - alpha / a) / a0],
            z: [0.; 2],
        }
    }
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}
/// Estado do equalizador de um fluxo; recalcula os filtros quando os ajustes mudam.
pub struct Eq {
    rate: f64,
    channels: usize,
    bands: Vec<[Biquad; 10]>,
    seen: u32,
    active: bool,
    pending: Vec<f32>,
}
impl Eq {
    pub fn new(rate: u32, channels: u16) -> Self {
        let mut eq = Self {
            rate: rate as f64,
            channels: channels.max(1) as usize,
            bands: vec![[Biquad::default(); 10]; channels.max(1) as usize],
            seen: 0,
            active: false,
            pending: Vec::with_capacity(1024),
        };
        eq.refresh();
        eq
    }
    fn refresh(&mut self) {
        let v = VERSION.load(Relaxed);
        if v == self.seen {
            return;
        }
        self.seen = v;
        self.active = enabled() && (0..10).any(|i| GAINS[i].load(Relaxed) != 0);
        for ch in &mut self.bands {
            for (i, f) in ch.iter_mut().enumerate() {
                let z = f.z;
                *f = Biquad::peaking(self.rate, BANDS[i], GAINS[i].load(Relaxed) as f64 / 10.);
                f.z = z;
            }
        }
    }
    /// Processa uma amostra em [-1, 1] do canal `ch` e a entrega ao visualizador.
    pub fn sample(&mut self, ch: usize, x: f64) -> f64 {
        let mut y = x;
        if self.active {
            for f in &mut self.bands[ch % self.channels] {
                y = f.run(y)
            }
        }
        if ch % self.channels == 0 {
            self.pending.push(y as f32);
            if self.pending.len() >= 512 {
                self.flush()
            }
        }
        y
    }
    pub fn tick(&mut self) {
        self.refresh()
    }
    fn flush(&mut self) {
        if let Ok(mut tap) = TAP.try_lock() {
            tap.extend_from_slice(&self.pending);
            let extra = tap.len().saturating_sub(TAP_LEN);
            tap.drain(..extra);
            LAST.store(now_ms(), Relaxed);
        }
        self.pending.clear()
    }
}
/// As últimas amostras (mono) tocadas.
pub fn recent() -> Vec<f32> {
    TAP.lock().map(|t| t.clone()).unwrap_or_default()
}
pub fn clear_tap() {
    if let Ok(mut t) = TAP.lock() {
        t.clear()
    }
}
/// Espectro em `bars` faixas espaçadas em escala logarítmica, de 0 a 1.
pub fn spectrum(samples: &[f32], bars: usize, rate: f32) -> Vec<f32> {
    const N: usize = 2048;
    if samples.len() < N || bars == 0 {
        return vec![0.; bars];
    }
    let s = &samples[samples.len() - N..];
    let (mut re, mut im): (Vec<f64>, Vec<f64>) = (
        s.iter()
            .enumerate()
            .map(|(i, x)| *x as f64 * (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / N as f64).cos()))
            .collect(),
        vec![0.; N],
    );
    fft(&mut re, &mut im);
    let mag: Vec<f64> = (0..N / 2).map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt() / (N as f64 / 4.)).collect();
    let (lo, hi) = (40f64, (rate as f64 / 2.).min(16000.));
    (0..bars)
        .map(|b| {
            let f0 = lo * (hi / lo).powf(b as f64 / bars as f64);
            let f1 = lo * (hi / lo).powf((b + 1) as f64 / bars as f64);
            let bin = |f: f64| ((f / rate as f64 * N as f64) as usize).clamp(1, N / 2 - 1);
            let (a, z) = (bin(f0), bin(f1).max(bin(f0) + 1).min(N / 2));
            let peak = mag[a..z].iter().cloned().fold(0., f64::max);
            // Escala em dB, de -70 a 0.
            ((20. * peak.max(1e-9).log10() + 70.) / 70.).clamp(0., 1.) as f32
        })
        .collect()
}
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j)
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -std::f64::consts::TAU / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1., 0.);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let n = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = n;
            }
        }
        len <<= 1;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spectrum_finds_the_tone() {
        let rate = 44100.;
        let tone: Vec<f32> = (0..4096).map(|i| (std::f32::consts::TAU * 1000. * i as f32 / rate).sin() * 0.5).collect();
        let bars = spectrum(&tone, 32, rate);
        let top = bars.iter().cloned().enumerate().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap();
        // 1 kHz fica na escala logarítmica entre 40 Hz e 16 kHz, perto da barra 15 de 32.
        assert!((13..=17).contains(&top.0), "barra {}", top.0);
        assert!(top.1 > 0.7);
        assert!(spectrum(&[0.; 4096], 32, rate).iter().all(|v| *v < 0.01));
    }
    #[test]
    fn boost_raises_the_band() {
        set_gain(5, 12.);
        set_enabled(true);
        let mut eq = Eq::new(44100, 1);
        let (mut peak_in, mut peak_out) = (0f64, 0f64);
        for i in 0..44100 {
            let x = (std::f64::consts::TAU * 1000. * i as f64 / 44100.).sin() * 0.1;
            let y = eq.sample(0, x);
            if i > 22050 {
                peak_in = peak_in.max(x.abs());
                peak_out = peak_out.max(y.abs());
            }
        }
        set_gain(5, 0.);
        set_enabled(false);
        assert!(peak_out > peak_in * 3.0, "{peak_out} vs {peak_in}");
    }
}
