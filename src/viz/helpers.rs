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



fn draw_floating_glyph(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    ch: char,
    x: i32,
    y: i32,
    scale: i32,
    color: Color,
) {
    let glyph: [u8; 7] = match ch.to_ascii_uppercase() {
        'A' => [14,17,17,31,17,17,17],
        'B' => [30,17,17,30,17,17,30],
        'C' => [14,17,16,16,16,17,14],
        'D' => [30,17,17,17,17,17,30],
        'E' => [31,16,16,30,16,16,31],
        'F' => [31,16,16,30,16,16,16],
        'G' => [14,17,16,23,17,17,15],
        'H' => [17,17,17,31,17,17,17],
        'I' => [31,4,4,4,4,4,31],
        'J' => [7,2,2,2,18,18,12],
        'K' => [17,18,20,24,20,18,17],
        'L' => [16,16,16,16,16,16,31],
        'M' => [17,27,21,21,17,17,17],
        'N' => [17,25,25,21,19,19,17],
        'O' => [14,17,17,17,17,17,14],
        'P' => [30,17,17,30,16,16,16],
        'Q' => [14,17,17,17,21,18,13],
        'R' => [30,17,17,30,20,18,17],
        'S' => [15,16,16,14,1,1,30],
        'T' => [31,4,4,4,4,4,4],
        'U' => [17,17,17,17,17,17,14],
        'V' => [17,17,17,17,17,10,4],
        'W' => [17,17,17,21,21,21,10],
        'X' => [17,17,10,4,10,17,17],
        'Y' => [17,17,10,4,4,4,4],
        'Z' => [31,1,2,4,8,16,31],

        '0' => [14,17,19,21,25,17,14],
        '1' => [4,12,4,4,4,4,14],
        '2' => [14,17,1,2,4,8,31],
        '3' => [30,1,1,14,1,1,30],
        '4' => [2,6,10,18,31,2,2],
        '5' => [31,16,16,30,1,1,30],
        '6' => [14,16,16,30,17,17,14],
        '7' => [31,1,2,4,8,8,8],
        '8' => [14,17,17,14,17,17,14],
        '9' => [14,17,17,15,1,1,14],

        '!' => [4,4,4,4,4,0,4],
        '?' => [14,17,1,2,4,0,4],
        '.' => [0,0,0,0,0,12,12],
        ',' => [0,0,0,0,4,4,8],
        ':' => [0,12,12,0,12,12,0],
        ';' => [0,12,12,0,4,4,8],
        '-' => [0,0,0,31,0,0,0],
        '_' => [0,0,0,0,0,0,31],
        '+' => [0,4,4,31,4,4,0],
        '=' => [0,31,0,31,0,0,0],
        '/' => [1,2,2,4,8,8,16],
        '\\' => [16,8,8,4,2,2,1],
        '*' => [0,21,14,31,14,21,0],
        '#' => [10,31,10,10,31,10,0],
        '(' => [2,4,8,8,8,4,2],
        ')' => [8,4,2,2,2,4,8],
        '[' => [14,8,8,8,8,8,14],
        ']' => [14,2,2,2,2,2,14],
        '<' => [2,4,8,16,8,4,2],
        '>' => [8,4,2,1,2,4,8],
        '♥' => [0,10,31,31,14,4,0],
        ' ' => [0,0,0,0,0,0,0],

        _ => [0,0,0,0,0,0,0],
    };

    for row in 0..7 {
        for col in 0..5 {
            if glyph[row] & (1 << (4 - col)) != 0 {
                for sy in 0..scale {
                    for sx in 0..scale {
                        plot(
                            canvas,
                            w,
                            h,
                            x + col as i32 * scale + sx,
                            y + row as i32 * scale + sy,
                            color,
                        );
                    }
                }
            }
        }
    }
}


pub fn draw_floating_text(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    words: &[&str]
) {
    if w < 10 || h < 10 {
        return;
    }

    let scale = (w.min(h) as i32 / 180).clamp(1, 3);

    for (i, word) in words.iter().enumerate() {
        let fi = i as f64;

        // Different movement speed for each phrase.
        let speed = 12.0 + fi * 3.0;

        // Continuous vertical movement.
        let travel = (t * speed + fi * 115.0)
            .rem_euclid(h as f64 + 35.0);

        let y = h as f64 - travel;

        // Floating horizontal movement.
        let wave = (t * 0.7 + fi * 2.0).sin()
            * w as f64 * 0.055;

        let lane = if i % 2 == 0 {
            0.17
        } else {
            0.76
        };

        let x = w as f64 * lane + wave;

        // Soft brightness animation.
        let glow = (t * 2.0 + fi * 1.7).sin().abs();

        let color = if glow > 0.8 {
            Color::Rgb(255, 180, 220)
        } else if glow > 0.45 {
            Color::Rgb(255, 85, 155)
        } else {
            Color::Rgb(190, 35, 105)
        };

        
        let mut cursor_x = x as i32;

        for ch in word.chars() {
            draw_floating_glyph(
                canvas,
                w,
                h,
                ch,
                cursor_x,
                y as i32,
                scale,
                color,
            );

            cursor_x += 6 * scale;
        }


        // Tiny glowing particle near each phrase.
        let sparkle_x = cursor_x + 3;
        let sparkle_y = y as i32 + 4;

        if glow > 0.7 {
            plot(
                canvas,
                w,
                h,
                sparkle_x,
                sparkle_y,
                Color::Rgb(255, 220, 240),
            );
        }
    }
}
