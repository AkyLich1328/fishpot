use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use image::{DynamicImage, imageops::FilterType};
use lofty::file::TaggedFileExt;
use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};

use crate::services::ytdlp::Track;

#[derive(Clone)]
pub struct CoverArt {
    pub lines: Vec<Line<'static>>,
}

/// Кэш RGB-пикселей 
#[derive(Clone)]
pub struct CachedCover {
    pub w: u32,
    pub h_cells: u32,
    pub pixels: Vec<[u8; 3]>,
}

static CACHE: OnceLock<Mutex<HashMap<(String, u16, u16), CachedCover>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<(String, u16, u16), CachedCover>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn load_image(track: &Track) -> Option<DynamicImage> {
    if let Some(local_path) = &track.local_path {
        if let Some(img) = from_id3(Path::new(local_path)) {
            return Some(img);
        }
    }

    if let Some(url) = &track.thumbnail_url {
        if let Some(img) = from_url(url) {
            return Some(img);
        }
    }

    if track.source.as_deref() == Some("youtube") || track.source.is_none() {
        for quality in &["maxresdefault", "sddefault", "hqdefault", "mqdefault"] {
            let url = format!("https://i.ytimg.com/vi/{}/{}.jpg", track.id, quality);
            if let Some(img) = from_url(&url) {
                return Some(img);
            }
        }
    }

    None
}

fn from_id3(path: &Path) -> Option<DynamicImage> {
    let tagged = lofty::read_from_path(path).ok()?;
    let tag = tagged.primary_tag()?;
    let pic = tag.pictures().first()?;
    image::load_from_memory(pic.data()).ok()
}

fn from_url(url: &str) -> Option<DynamicImage> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(5))
        .build();
    let resp = agent.get(url).call().ok()?;
    let mut bytes = Vec::new();
    resp.into_reader()
        .take(2 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .ok()?;
    image::load_from_memory(&bytes).ok()
}

fn crop_to_aspect(img: &DynamicImage, target_ratio: f32) -> DynamicImage {
    let w = img.width();
    let h = img.height();
    let current_ratio = w as f32 / h as f32;

    if (current_ratio - target_ratio).abs() < 0.01 {
        return img.clone();
    }

    let (new_w, new_h) = if current_ratio > target_ratio {
        ((h as f32 * target_ratio) as u32, h)
    } else {
        (w, (w as f32 / target_ratio) as u32)
    };

    let x = (w - new_w) / 2;
    let y = (h - new_h) / 2;
    img.crop_imm(x, y, new_w, new_h)
}

pub fn prepare_cached(track_id: &str, img: &DynamicImage, w: u16, h: u16) -> CachedCover {
    let key = (track_id.to_string(), w, h);

    if let Ok(lock) = cache().lock() {
        if let Some(cached) = lock.get(&key) {
            return cached.clone();
        }
    }

    let target_w = w.max(8) as u32;
    let target_h = (h.max(4) as u32) * 2;

    let target_ratio = target_w as f32 / target_h as f32;
    let cropped = crop_to_aspect(img, target_ratio);
    let sharpened = cropped.unsharpen(1.2, 3);
    let resized = sharpened.resize_exact(target_w, target_h, FilterType::Lanczos3);
    let rgb = resized.to_rgb8();

    let mut pixels = Vec::with_capacity((target_w * target_h) as usize);
    for py in 0..target_h {
        for px in 0..target_w {
            let p = rgb.get_pixel(px, py).0;
            pixels.push([p[0], p[1], p[2]]);
        }
    }

    let cached = CachedCover {
        w: target_w,
        h_cells: target_h / 2,
        pixels,
    };

    if let Ok(mut lock) = cache().lock() {
        lock.insert(key, cached.clone());
    }
    cached
}

pub fn render_reactive(
    cached: &CachedCover,
    bass: f64,
    mid: f64,
    treble: f64,
    time: f64,
) -> CoverArt {
    let w = cached.w;
    let h_cells = cached.h_cells;
    let h_pixels = h_cells * 2;

    let bass_s = bass.clamp(0.0, 1.0) as f32;
    let mid_s = mid.clamp(0.0, 1.0) as f32;
    let treble_s = treble.clamp(0.0, 1.0) as f32;

    let hue_shift = ((time as f32 * 0.08 + mid_s * 1.5) % 1.0) as f32;
    let hue_amount = 0.08 + mid_s * 0.32;

    let chroma = (bass_s * bass_s * 10.0) as i32;

    //тряска
    let beat = (time * 5.0) as f32;
    let hit = (beat.sin() * 0.5 + 0.5).powi(10);
    let shake_x = ((hit * bass_s * 4.0) as i32).clamp(-4, 4);
    let shake_y = (((beat * 1.7).cos() * 0.5 + 0.5) * bass_s * 2.0) as i32;

    let wave_freq = 0.12 + mid_s * 0.30;
    let wave_amp = mid_s * 3.5;
    let wave_phase = (time * 1.5) as f32;

    let warm = bass_s * 18.0;     // добавляем R
    let cool = treble_s * 12.0;   // добавляем B

    let bloom_threshold = 210.0 - treble_s * 40.0;
    let bloom_strength = 0.15 + treble_s * 0.45;

    let grain_amount = 3.0 + bass_s * 12.0;

    let vignette_strength = 0.65;
    let brightness = 0.85 + bass_s * 0.35;
    let saturation = 1.0 + mid_s * 0.55;
    let contrast = 1.0 + (1.0 - bass_s) * 0.10;

    let cx = w as f32 / 2.0;
    let cy = h_pixels as f32 / 2.0;
    let max_dist_sq = cx * cx + cy * cy;

    let mut lines = Vec::with_capacity(h_cells as usize);

    for cy_idx in 0..h_cells {
        let mut spans = Vec::with_capacity(w as usize);

        for cx_idx in 0..w {
            // Wave + shake смещают координаты выборки
            let wave = ((cx_idx as f32 * wave_freq + wave_phase).sin() * wave_amp) as i32;
            let src_x = (cx_idx as i32 + wave + shake_x).rem_euclid(w as i32) as u32;
            let src_y = (cy_idx as i32 + shake_y).rem_euclid(h_cells as i32) as u32;

            let top_y = src_y * 2;
            let bot_y = src_y * 2 + 1;

            let top = sample_chromatic(cached, src_x, top_y, chroma);
            let bot = sample_chromatic(cached, src_x, bot_y, chroma);

            let top_c = apply_chain(
                top, cx_idx, top_y, cx, cy, max_dist_sq,
                brightness, saturation, contrast,
                vignette_strength, warm, cool,
                bloom_threshold, bloom_strength, grain_amount,
                hue_shift, hue_amount, treble_s, time, false,
            );
            let bot_c = apply_chain(
                bot, cx_idx, bot_y, cx, cy, max_dist_sq,
                brightness, saturation, contrast,
                vignette_strength, warm, cool,
                bloom_threshold, bloom_strength, grain_amount,
                hue_shift, hue_amount, treble_s, time, true,
            );

            spans.push(Span::styled("▀", Style::default().fg(top_c).bg(bot_c)));
        }
        lines.push(Line::from(spans));
    }

    CoverArt { lines }
}

fn sample_chromatic(cached: &CachedCover, x: u32, y: u32, shift: i32) -> [u8; 3] {
    if shift == 0 {
        return cached.pixels[(y * cached.w + x) as usize];
    }
    let w = cached.w;
    let xr = ((x as i32 + shift).rem_euclid(w as i32)) as u32;
    let xb = ((x as i32 - shift).rem_euclid(w as i32)) as u32;
    let r = cached.pixels[(y * w + xr) as usize][0];
    let g = cached.pixels[(y * w + x) as usize][1];
    let b = cached.pixels[(y * w + xb) as usize][2];
    [r, g, b]
}

#[allow(clippy::too_many_arguments)]
fn apply_chain(
    rgb: [u8; 3],
    x: u32, y: u32, cx: f32, cy: f32, max_dist_sq: f32,
    brightness: f32, saturation: f32, contrast: f32,
    vignette_strength: f32, warm: f32, cool: f32,
    bloom_threshold: f32, bloom_strength: f32, grain_amount: f32,
    hue_shift: f32, hue_amount: f32,
    treble: f32, time: f64, is_bottom: bool,
) -> Color {
    let mut r = rgb[0] as f32;
    let mut g = rgb[1] as f32;
    let mut b = rgb[2] as f32;

    r = (r - 128.0) * contrast + 128.0;
    g = (g - 128.0) * contrast + 128.0;
    b = (b - 128.0) * contrast + 128.0;

    r *= brightness; g *= brightness; b *= brightness;

    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    r = luma + (r - luma) * saturation;
    g = luma + (g - luma) * saturation;
    b = luma + (b - luma) * saturation;

    r += warm;
    b += cool;

    let pixel_luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if pixel_luma > bloom_threshold {
        let f = ((pixel_luma - bloom_threshold) / (255.0 - bloom_threshold)) * bloom_strength;
        r += (255.0 - r) * f;
        g += (255.0 - g) * f;
        b += (255.0 - b) * f;
    }

    let dx = x as f32 - cx;
    let dy = y as f32 - cy;
    let vignette = 1.0 - (dx * dx + dy * dy) / max_dist_sq * vignette_strength;
    r *= vignette; g *= vignette; b *= vignette;

    if is_bottom {
        let s = 0.90;
        r *= s; g *= s; b *= s;
    }

    let seed = (x.wrapping_mul(73856093)
        ^ y.wrapping_mul(19349663)
        ^ (time * 1000.0) as u32) as u32;
    let hash = seed.wrapping_mul(2654435761);
    let n = ((hash & 0xFF) as f32 / 255.0 - 0.5) * 2.0 * grain_amount;
    r += n; g += n; b += n;

    if treble > 0.35 {
        let hash_norm = (hash & 0xFFFF) as f32 / 65535.0;
        if hash_norm < 0.02 * treble {
            let sparkle = ((time * 8.0 + (hash & 0xFF) as f64).sin() * 0.5 + 0.5) as f32;
            if sparkle > 0.6 {
                let boost = (sparkle - 0.6) / 0.4 * 200.0;
                r = r.max(180.0) + boost;
                g = g.max(180.0) + boost;
                b = b.max(180.0) + boost;
            }
        }
    }

    if hue_amount > 0.01 {
        let (hr, hg, hb) = shift_hue(r, g, b, hue_shift);
        r = r + (hr - r) * hue_amount;
        g = g + (hg - g) * hue_amount;
        b = b + (hb - b) * hue_amount;
    }

    Color::Rgb(
        r.clamp(0.0, 255.0) as u8,
        g.clamp(0.0, 255.0) as u8,
        b.clamp(0.0, 255.0) as u8,
    )
}

/// Сдвигает оттенок RGB-пикселя через HSV. Возвращает новый RGB
fn shift_hue(r: f32, g: f32, b: f32, hue_shift: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta < 5.0 {
        return (r, g, b); 
    }

    let mut h = if (max - r).abs() < 0.01 {
        ((g - b) / delta) % 6.0
    } else if (max - g).abs() < 0.01 {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };

    h = (h / 6.0 + hue_shift).rem_euclid(1.0);

    let s = delta / max.max(1.0);
    let v = max / 255.0;

    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    let (r2, g2, b2) = match (i as i32).rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };

    (r2 * 255.0, g2 * 255.0, b2 * 255.0)
}