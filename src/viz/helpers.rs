use ratatui::style::Color;

pub fn plot(c: &mut [(u8, Color)], w: usize, h: usize, x: i32, y: i32, col: Color) {
    if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        c[y as usize * w + x as usize] = (1, col);
    }
}

pub fn draw_line(canvas: &mut [(u8, Color)], w: usize, h: usize, x0: i32, y0: i32, x1: i32, y1: i32, col: Color) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut x = x0;
    let mut y = y0;

    loop {
        plot(canvas, w, h, x, y, col);
        if x == x1 && y == y1 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x += sx; }
        if e2 <= dx { err += dx; y += sy; }
    }
}

pub fn get_gradient(ratio: f64) -> Color {
    let r = if ratio < 0.5 { (ratio * 2.0 * 150.0) as u8 } else { (150.0 + (ratio - 0.5) * 2.0 * 105.0) as u8 };
    let g = if ratio < 0.5 { (ratio * 2.0 * 50.0) as u8 } else { (50.0 + (ratio - 0.5) * 2.0 * 205.0) as u8 };
    let b = if ratio < 0.5 { (255.0 - ratio * 2.0 * 155.0) as u8 } else { (100.0 - (ratio - 0.5) * 2.0 * 100.0) as u8 };
    Color::Rgb(r, g, b)
}

pub fn braille(dx: u8, dy: u8) -> u32 {
    match (dx, dy) {
        (0, 0) => 0x01, (0, 1) => 0x02, (0, 2) => 0x04, (1, 0) => 0x08,
        (1, 1) => 0x10, (1, 2) => 0x20, (0, 3) => 0x40, (1, 3) => 0x80, _ => 0,
    }
}

pub fn rotate_3d(x: f64, y: f64, z: f64, ax: f64, ay: f64) -> (f64, f64, f64) {
    let y1 = y * ax.cos() - z * ax.sin();
    let z1 = y * ax.sin() + z * ax.cos();
    (x * ay.cos() + z1 * ay.sin(), y1, -x * ay.sin() + z1 * ay.cos())
}

pub fn plot_f64(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    x: f64,
    y: f64,
    color: Color,
) {
    plot(canvas, w, h, x.round() as i32, y.round() as i32, color);
}

pub fn draw_line_f64(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    color: Color,
) {
    draw_line(
        canvas,
        w,
        h,
        x0.round() as i32,
        y0.round() as i32,
        x1.round() as i32,
        y1.round() as i32,
        color,
    );
}

pub fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let h6 = (h % 1.0) * 6.0;
    let i = h6.floor() as i32;
    let f = h6 - i as f64;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p), 1 => (q, v, p), 2 => (p, v, t), 3 => (p, q, v), 4 => (t, p, v), _ => (v, p, q),
    };
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}