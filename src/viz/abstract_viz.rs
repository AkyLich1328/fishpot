use ratatui::{style::{Color},};
use super::helpers::*;

//===Радиальные волны====
pub fn draw_radial(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    freqs: &[f64],
) {
    if w < 4 || h < 4 {
        return;
    }

    let tau = std::f64::consts::PI * 2.0;
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);

    let max_r = w.min(h) as f64 * 0.48;
    let base_r = max_r * 0.13;

    let get_freq = |i: usize| -> f64 {
        freqs.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0)
    };

    let count = freqs.len().max(1);
    let bass = get_freq(0);
    let mid = get_freq(count / 3);
    let treble = get_freq(count * 2 / 3);

    for cloud in 0..8 {
        let phase = cloud as f64 * 0.83 + t * 0.09;

        let nx = cx + phase.cos() * max_r * 0.48;
        let ny = cy + phase.sin() * max_r * 0.38;

        let radius = max_r * (0.15 + (cloud % 3) as f64 * 0.045);

        for i in 0..160 {
            let a = i as f64 / 160.0 * tau;
            let wobble = 1.0 + (a * 4.0 + t + phase).sin() * 0.12;

            let x = nx + a.cos() * radius * wobble;
            let y = ny + a.sin() * radius * 0.5 * wobble;

            let brightness = 0.12 + (a * 3.0 + t).sin().abs() * 0.10;

            let color = match cloud % 4 {
                0 => Color::Rgb(
                    (90.0 * brightness) as u8,
                    (20.0 * brightness) as u8,
                    (220.0 * brightness) as u8,
                ),
                1 => Color::Rgb(
                    (15.0 * brightness) as u8,
                    (100.0 * brightness) as u8,
                    (255.0 * brightness) as u8,
                ),
                2 => Color::Rgb(
                    (190.0 * brightness) as u8,
                    (25.0 * brightness) as u8,
                    (130.0 * brightness) as u8,
                ),
                _ => Color::Rgb(
                    (30.0 * brightness) as u8,
                    (180.0 * brightness) as u8,
                    (200.0 * brightness) as u8,
                ),
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    for i in 0..220 {
        let seed = i as f64;

        let sx = (seed * 127.1).sin() * 43758.5453;
        let sy = (seed * 269.5).sin() * 23421.631;

        let x = (sx.fract().abs() * w as f64) as i32;
        let y = (sy.fract().abs() * h as f64) as i32;

        let twinkle = (t * (1.0 + seed % 4.0) + seed).sin().abs();
        let brightness = 0.15 + twinkle * 0.65;

        let color = Color::Rgb(
            (100.0 * brightness) as u8,
            (130.0 * brightness) as u8,
            (220.0 * brightness) as u8,
        );

        plot(canvas, w, h, x, y, color);

        if i % 24 == 0 && twinkle > 0.65 {
            plot(canvas, w, h, x + 1, y, color);
            plot(canvas, w, h, x - 1, y, color);
            plot(canvas, w, h, x, y + 1, color);
            plot(canvas, w, h, x, y - 1, color);
        }
    }

    for ring in 0..10 {
        let radius = base_r * (1.0 + ring as f64 * 0.48)
            * (1.0 + bass * 0.12);

        let rotation = t * (0.18 + ring as f64 * 0.035)
            * if ring % 2 == 0 { 1.0 } else { -1.0 };

        let mut prev = None;

        for i in 0..=180 {
            let a = i as f64 / 180.0 * tau + rotation;

            let distortion = 1.0
                + (a * 6.0 + t * 2.0).sin() * (0.015 + mid * 0.035);

            let x = cx + a.cos() * radius * distortion;
            let y = cy + a.sin() * radius * distortion * 0.72;

            let current = (x as i32, y as i32);

            let fade = 1.0 - ring as f64 / 11.0;

            let color = Color::Rgb(
                (45.0 * fade) as u8,
                (35.0 * fade) as u8,
                (120.0 * fade) as u8,
            );

            if let Some((px, py)) = prev {
                draw_line(
                    canvas, w, h,
                    px, py,
                    current.0, current.1,
                    color,
                );
            }

            prev = Some(current);
        }
    }

    let ray_count = 144usize.max(count);

    for i in 0..ray_count {
        let index = i % count;
        let f = get_freq(index);

        let angle = i as f64 / ray_count as f64 * tau + t * 0.12;

        let wave = (t * 3.0 + i as f64 * 0.19).sin();

        let length = base_r
            + max_r * (0.12 + f * 0.83)
            + wave * (2.0 + mid * 5.0);

        let width = if f > 0.65 {
            2
        } else if f > 0.3 {
            1
        } else {
            0
        };

        let mut prev = None;

        let steps = (length * 2.0).max(8.0) as usize;

        for step in 0..=steps {
            let ratio = step as f64 / steps as f64;
            let radius = base_r + length * ratio;

            let bend = (t * 2.0 + ratio * 5.0 + i as f64 * 0.1).sin()
                * (0.035 + f * 0.06);

            let a = angle + bend * ratio;

            let x = cx + a.cos() * radius;
            let y = cy + a.sin() * radius * 0.78;

            let current = (x as i32, y as i32);

            let color_phase = (
                ratio * 0.72
                    + i as f64 / ray_count as f64 * 0.28
                    + t * 0.08
            ).rem_euclid(1.0);

            let gradient = get_gradient(color_phase);

            let intensity = (0.55 + f * 0.7 + treble * 0.2)
                .min(1.0);

            let color = match gradient {
                Color::Rgb(r, g, b) => Color::Rgb(
                    (r as f64 * intensity).min(255.0) as u8,
                    (g as f64 * intensity).min(255.0) as u8,
                    (b as f64 * intensity).min(255.0) as u8,
                ),
                other => other,
            };

            if let Some((px, py)) = prev {
                draw_line(
                    canvas, w, h,
                    px, py,
                    current.0, current.1,
                    color,
                );
            }

            if width > 0 && step % 2 == 0 {
                let glow = Color::Rgb(
                    (30.0 + f * 70.0) as u8,
                    (70.0 + f * 100.0) as u8,
                    (140.0 + f * 100.0) as u8,
                );

                plot(canvas, w, h, current.0 + 1, current.1, glow);
                plot(canvas, w, h, current.0 - 1, current.1, glow);
            }

            prev = Some(current);
        }

        let tip_x = cx + angle.cos() * (base_r + length);
        let tip_y = cy + angle.sin() * (base_r + length) * 0.78;

        if f > 0.12 {
            let tip_color = Color::Rgb(
                150,
                (160.0 + f * 95.0) as u8,
                255,
            );

            plot(canvas, w, h, tip_x as i32, tip_y as i32, tip_color);
        }
    }

    for i in 0..48 {
        let seed = i as f64 * 2.399;
        let speed = 0.35 + (i % 6) as f64 * 0.12;

        let angle = seed + t * speed;
        let orbit = max_r * (0.22 + (seed * 1.7).sin().abs() * 0.68);

        let x = cx + angle.cos() * orbit;
        let y = cy + angle.sin() * orbit * 0.78;

        let brightness = (
            0.3 + 0.7 * (t * 3.0 + seed).sin().abs()
        ) * (0.65 + treble * 0.35);

        let color = Color::Rgb(
            (110.0 * brightness) as u8,
            (160.0 * brightness) as u8,
            255,
        );

        let px = x as i32;
        let py = y as i32;

        plot(canvas, w, h, px, py, color);

        for trail in 1..=4 {
            let a = angle - trail as f64 * 0.04;

            let tx = cx + a.cos() * orbit;
            let ty = cy + a.sin() * orbit * 0.78;

            let fade = 1.0 - trail as f64 * 0.2;

            let trail_color = Color::Rgb(
                (70.0 * brightness * fade) as u8,
                (100.0 * brightness * fade) as u8,
                (220.0 * brightness * fade) as u8,
            );

            plot(canvas, w, h, tx as i32, ty as i32, trail_color);
        }
    }

    let core_r = base_r * (0.8 + bass * 0.5);
    let core_pulse = 1.0 + (t * 5.0).sin() * 0.15;

    for ring in 0..8 {
        let radius = core_r * (0.3 + ring as f64 * 0.42) * core_pulse;
        let alpha = 1.0 - ring as f64 / 9.0;

        let color = Color::Rgb(
            (120.0 * alpha) as u8,
            (70.0 * alpha) as u8,
            (255.0 * alpha) as u8,
        );

        let mut prev = None;

        for a in 0..=100 {
            let angle = a as f64 / 100.0 * tau;
            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius * 0.7;

            let current = (x as i32, y as i32);

            if let Some((px, py)) = prev {
                draw_line(
                    canvas, w, h,
                    px, py,
                    current.0, current.1,
                    color,
                );
            }

            prev = Some(current);
        }
    }

    for dx in -2..=2 {
        for dy in -2..=2 {
            if dx * dx + dy * dy <= 4 {
                plot(
                    canvas,
                    w,
                    h,
                    cx as i32 + dx,
                    cy as i32 + dy,
                    Color::Rgb(220, 190, 255),
                );
            }
        }
    }

    if bass > 0.04 {
        let phase = (t * 1.4).fract();
        let radius = max_r * (0.15 + phase * 1.1);
        let fade = (1.0 - phase) * bass;

        let color = Color::Rgb(
            (140.0 * fade) as u8,
            (60.0 * fade) as u8,
            (255.0 * fade) as u8,
        );

        let mut prev = None;

        for i in 0..=240 {
            let a = i as f64 / 240.0 * tau;

            let x = cx + a.cos() * radius;
            let y = cy + a.sin() * radius * 0.78;

            let current = (x as i32, y as i32);

            if let Some((px, py)) = prev {
                draw_line(
                    canvas, w, h,
                    px, py,
                    current.0, current.1,
                    color,
                );
            }

            prev = Some(current);
        }
    }
}

//===Плазма====
pub fn draw_plasma(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    _mid: f64,
    _treble: f64,
) {
    for y in 0..h {
        for x in 0..w {
            let xf = x as f64 * 0.02;
            let yf = y as f64 * 0.04;

            // Формула плазмы
            let v1 = (xf * 2.0 + t).sin();
            let v2 = (yf * 2.0 - t).cos();
            let v3 = ((xf + yf) * 1.5 + t * 1.5).sin();
            let v4 = ((xf.powi(2) + yf.powi(2)).sqrt() * 3.0 - t * 2.0).cos();

            // Суммируем и нормализуем от -4..4 в 0..1
            let plasma = (v1 + v2 + v3 + v4 + 4.0) / 8.0;

            let final_v = (plasma * (1.0 + bass * 2.0)).fract().abs();

            let col = get_gradient(final_v);
            plot(canvas, w, h, x as i32, y as i32, col);
        }
    }
}

//===Спинограф====
pub fn draw_spirograph(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    if w < 4 || h < 4 {
        return;
    }

    let tau = std::f64::consts::PI * 2.0;
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    // Максимально используем доступное пространство
    let max_r = (w.min(h) as f64 * 0.49).max(2.0);
    let pulse = 1.0 + bass * 0.13;

    for i in 0..9 {
        let phase = i as f64 * 0.71 + t * 0.12;
        let nx = cx + phase.cos() * max_r * 0.42;
        let ny = cy + phase.sin() * max_r * 0.36;

        let radius = max_r * (0.16 + (i % 3) as f64 * 0.055);

        for j in 0..180 {
            let a = j as f64 / 180.0 * tau;
            let variation = (a * 5.0 + t + i as f64).sin() * 0.08;
            let r = radius * (0.7 + variation);

            let x = nx + a.cos() * r;
            let y = ny + a.sin() * r * 0.5;

            let fade = 0.12 + (a * 3.0 + t).sin().abs() * 0.08;

            let col = if i % 3 == 0 {
                Color::Rgb(
                    (65.0 * fade) as u8,
                    (15.0 * fade) as u8,
                    (210.0 * fade) as u8,
                )
            } else if i % 3 == 1 {
                Color::Rgb(
                    (10.0 * fade) as u8,
                    (90.0 * fade) as u8,
                    (230.0 * fade) as u8,
                )
            } else {
                Color::Rgb(
                    (180.0 * fade) as u8,
                    (20.0 * fade) as u8,
                    (130.0 * fade) as u8,
                )
            };

            plot(canvas, w, h, x as i32, y as i32, col);
        }
    }

    for i in 0..260 {
        let seed = i as f64;
        let sx = (seed * 127.1).sin() * 43758.5453;
        let sy = (seed * 269.5).sin() * 23421.631;

        let fx = sx.fract().abs();
        let fy = sy.fract().abs();

        let x = (fx * w as f64) as i32;
        let y = (fy * h as f64) as i32;

        let twinkle = (t * (1.0 + (seed % 5.0)) + seed).sin().abs();
        let brightness = 0.15 + twinkle * 0.65;

        let color = if i % 9 == 0 {
            Color::Rgb(
                (100.0 * brightness) as u8,
                (150.0 * brightness) as u8,
                (255.0 * brightness) as u8,
            )
        } else {
            Color::Rgb(
                (110.0 * brightness) as u8,
                (120.0 * brightness) as u8,
                (180.0 * brightness) as u8,
            )
        };

        plot(canvas, w, h, x, y, color);

        if i % 31 == 0 && twinkle > 0.7 {
            plot(canvas, w, h, x + 1, y, color);
            plot(canvas, w, h, x - 1, y, color);
            plot(canvas, w, h, x, y + 1, color);
            plot(canvas, w, h, x, y - 1, color);
        }
    }

    for i in 0..12 {
        let radius = max_r * (0.18 + i as f64 * 0.085);
        let mut prev = None;

        for j in 0..=180 {
            let a = j as f64 / 180.0 * tau;
            let x = cx + a.cos() * radius;
            let y = cy + a.sin() * radius * 0.5;

            let current = (x as i32, y as i32);

            if let Some((px, py)) = prev {
                let col = Color::Rgb(9, 15, 42);
                draw_line(canvas, w, h, px, py, current.0, current.1, col);
            }

            prev = Some(current);
        }
    }

    let layers = [
        (7.0, 0.37, 1.00, 0.0),
        (9.0, 0.30, 0.90, 1.2),
        (5.0, 0.48, 0.85, 2.5),
        (11.0, 0.20, 0.75, 0.7),
        (13.0, 0.15, 0.65, 1.9),
    ];

    let steps = 1900;

    for (layer, &(k, d_factor, opacity, phase)) in layers.iter().enumerate() {
        let r = 1.0;
        let big_r = k * r;

        let d = big_r * (
            d_factor + treble * 0.12 + mid * 0.07
        );

        let scale = max_r * 0.94 / (big_r * 1.65);

        let direction = if layer % 2 == 0 { 1.0 } else { -1.0 };
        let rotation = t * (0.22 + mid * 0.2) * direction + phase;

        let sin_rot = rotation.sin();
        let cos_rot = rotation.cos();

        let mut prev: Option<(i32, i32)> = None;

        for i in 0..=steps {
            let progress = i as f64 / steps as f64;
            let angle = progress * tau;

            let modulation = 1.0
                + (angle * 4.0 + t * 2.0 + phase).sin()
                    * (0.025 + mid * 0.035);

            let x = (big_r - r) * angle.cos()
                + d * (((big_r - r) / r) * angle).cos();

            let y = (big_r - r) * angle.sin()
                - d * (((big_r - r) / r) * angle).sin();

            let x = x * modulation * pulse;
            let y = y * modulation * pulse;

            let rx = x * cos_rot - y * sin_rot;
            let ry = x * sin_rot + y * cos_rot;

            let px = cx + rx * scale;
            let py = cy + ry * scale * 0.78;

            let current = (px as i32, py as i32);

            let color_phase = (
                progress * 1.5
                    + t * 0.09
                    + phase * 0.12
                    + layer as f64 * 0.13
            ).rem_euclid(1.0);

            let gradient = get_gradient(color_phase);

            if let Some((cr, cg, cb)) = match gradient {
                Color::Rgb(r, g, b) => Some((r, g, b)),
                _ => None,
            } {
                let intensity = opacity * (0.75 + treble * 0.35);

                let bright = Color::Rgb(
                    (cr as f64 * intensity).min(255.0) as u8,
                    (cg as f64 * intensity).min(255.0) as u8,
                    (cb as f64 * intensity).min(255.0) as u8,
                );

                if let Some((px0, py0)) = prev {
                    draw_line(
                        canvas, w, h,
                        px0, py0,
                        current.0, current.1,
                        bright,
                    );

                    if layer == 0 || layer == 1 {
                        let glow = Color::Rgb(
                            35,
                            (35.0 + treble * 75.0) as u8,
                            (100.0 + bass * 130.0) as u8,
                        );

                        if i % 2 == 0 {
                            plot(canvas, w, h, current.0 + 1, current.1, glow);
                            plot(canvas, w, h, current.0 - 1, current.1, glow);
                            plot(canvas, w, h, current.0, current.1 + 1, glow);
                            plot(canvas, w, h, current.0, current.1 - 1, glow);
                        }
                    }
                }

                if i % 35 == 0 {
                    let shine = (t * 3.0 + progress * 25.0 + phase).sin().abs();

                    if shine > 0.35 {
                        let sparkle = Color::Rgb(
                            (150.0 * shine) as u8,
                            (190.0 * shine) as u8,
                            255,
                        );

                        plot(canvas, w, h, current.0, current.1, sparkle);
                    }
                }
            }

            prev = Some(current);
        }
    }

    for arc in 0..8 {
        let phase = t * (0.6 + arc as f64 * 0.08)
            + arc as f64 * 0.8;

        let radius = max_r * (0.84 + (arc % 3) as f64 * 0.055);

        let start = phase;
        let length = 0.35 + treble * 0.4;

        let mut prev = None;

        for i in 0..=90 {
            let a = start + i as f64 / 90.0 * length;

            let wobble = 1.0 + (a * 12.0 + t * 3.0).sin() * 0.025;

            let x = cx + a.cos() * radius * wobble;
            let y = cy + a.sin() * radius * 0.78 * wobble;

            let current = (x as i32, y as i32);

            let color = Color::Rgb(
                (80.0 + treble * 100.0) as u8,
                35,
                (180.0 + bass * 75.0) as u8,
            );

            if let Some((px, py)) = prev {
                draw_line(canvas, w, h, px, py, current.0, current.1, color);
            }

            prev = Some(current);
        }
    }

    let core = 4.0 + bass * 5.0;
    let core_pulse = 1.0 + (t * 5.0).sin() * 0.14;

    for ring in 0..9 {
        let radius = core * (0.5 + ring as f64 * 0.48) * core_pulse;
        let alpha = 1.0 - ring as f64 / 10.0;

        let color = Color::Rgb(
            (120.0 * alpha) as u8,
            (55.0 * alpha) as u8,
            (255.0 * alpha) as u8,
        );

        let mut prev = None;

        for i in 0..=100 {
            let a = i as f64 / 100.0 * tau;
            let x = cx + a.cos() * radius;
            let y = cy + a.sin() * radius * 0.65;

            let current = (x as i32, y as i32);

            if let Some((px, py)) = prev {
                draw_line(canvas, w, h, px, py, current.0, current.1, color);
            }

            prev = Some(current);
        }
    }

    let nucleus = Color::Rgb(210, 170, 255);

    for dx in -2..=2 {
        for dy in -2..=2 {
            if dx * dx + dy * dy <= 4 {
                plot(
                    canvas, w, h,
                    cx as i32 + dx,
                    cy as i32 + dy,
                    nucleus,
                );
            }
        }
    }

    for i in 0..55 {
        let seed = i as f64 * 2.399;
        let speed = 0.4 + (i % 7) as f64 * 0.09;
        let angle = seed + t * speed;

        let orbit = max_r * (
            0.32 + (seed * 2.1).sin().abs() * 0.60
        );

        let x = cx + angle.cos() * orbit;
        let y = cy + angle.sin() * orbit * 0.78;

        let brightness = (
            0.35 + 0.65 * (t * 3.0 + seed).sin().abs()
        ) * (0.65 + treble * 0.35);

        let color = Color::Rgb(
            (110.0 * brightness) as u8,
            (160.0 * brightness) as u8,
            255,
        );

        let px = x as i32;
        let py = y as i32;

        plot(canvas, w, h, px, py, color);

        for trail in 1..=4 {
            let a = angle - trail as f64 * 0.045;

            let tx = cx + a.cos() * orbit;
            let ty = cy + a.sin() * orbit * 0.78;

            let fade = 1.0 - trail as f64 * 0.2;

            let trail_color = Color::Rgb(
                (70.0 * brightness * fade) as u8,
                (90.0 * brightness * fade) as u8,
                (220.0 * brightness * fade) as u8,
            );

            plot(canvas, w, h, tx as i32, ty as i32, trail_color);
        }
    }

    if bass > 0.04 {
        let phase = (t * 1.4).fract();
        let radius = max_r * (0.15 + phase * 1.1);
        let fade = (1.0 - phase) * bass;

        let color = Color::Rgb(
            (130.0 * fade) as u8,
            (45.0 * fade) as u8,
            (255.0 * fade) as u8,
        );

        let mut prev = None;

        for i in 0..=240 {
            let a = i as f64 / 240.0 * tau;
            let x = cx + a.cos() * radius;
            let y = cy + a.sin() * radius * 0.78;

            let current = (x as i32, y as i32);

            if let Some((px, py)) = prev {
                draw_line(canvas, w, h, px, py, current.0, current.1, color);
            }

            prev = Some(current);
        }
    }
}

//===ДНК====
pub fn draw_dna(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    if w < 4 || h < 4 {
        return;
    }

    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let tau = std::f64::consts::PI * 2.0;

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let max_h = h as f64 * 0.46;
    let helix_h = max_h * 2.0;

    let radius = (w.min(h) as f64 * 0.25)
        * (1.0 + bass * 0.25);

    let speed = 1.4 + mid * 3.0;
    let turns = 3.5;
    let pairs = 180usize;

    let perspective = 180.0;

    let project = |x: f64, y: f64, z: f64| -> (i32, i32, f64) {
        let scale = perspective / (perspective + z + radius * 1.5);
        (
            (cx + x * scale) as i32,
            (cy + y * scale) as i32,
            scale,
        )
    };

    for i in 0..100 {
        let seed = i as f64;

        let x = (seed * 127.1 + t * 0.13).sin();
        let y = (seed * 311.7 + t * 0.08).cos();

        let px = (cx + x * w as f64 * 0.49) as i32;
        let py = (cy + y * h as f64 * 0.49) as i32;

        let pulse = ((t * 2.0 + seed).sin() * 0.5 + 0.5)
            * (0.25 + treble * 0.75);

        if pulse > 0.45 {
            plot(
                canvas,
                w,
                h,
                px,
                py,
                Color::Rgb(
                    15,
                    (50.0 + pulse * 80.0) as u8,
                    (100.0 + pulse * 120.0) as u8,
                ),
            );
        }
    }

    for ring in 0..5 {
        let r = radius * (1.25 + ring as f64 * 0.16);
        let rotation = t * (0.15 + ring as f64 * 0.04);

        let segments = 160;

        for i in 0..segments {
            let a = i as f64 / segments as f64 * tau;

            let x = a.cos() * r;
            let y = a.sin() * r * 0.20;

            let px = cx + x * rotation.cos() - y * rotation.sin();
            let py = cy + x * rotation.sin() * 0.15 + y;

            let brightness = ((a * 3.0 + t + ring as f64).sin() * 0.5 + 0.5)
                * (0.25 + treble * 0.45);

            if brightness > 0.35 {
                plot(
                    canvas,
                    w,
                    h,
                    px as i32,
                    py as i32,
                    Color::Rgb(
                        20,
                        (40.0 + brightness * 80.0) as u8,
                        (100.0 + brightness * 130.0) as u8,
                    ),
                );
            }
        }
    }

    let mut prev_a: Option<(i32, i32)> = None;
    let mut prev_b: Option<(i32, i32)> = None;

    let mut prev_a_glow: Option<(i32, i32)> = None;
    let mut prev_b_glow: Option<(i32, i32)> = None;

    for i in 0..pairs {
        let p = i as f64 / (pairs - 1) as f64;

        let y = (p - 0.5) * helix_h;

        let wave = p * tau * turns + t * speed;

        let breathing = 1.0
            + (t * 2.0 + p * 12.0).sin() * 0.035
            + bass * 0.12;

        let r = radius * breathing;

        let x1 = r * wave.cos();
        let z1 = r * wave.sin();

        let x2 = r * (wave + std::f64::consts::PI).cos();
        let z2 = r * (wave + std::f64::consts::PI).sin();

        let vertical_wave = (wave * 2.0 + t * 2.0).sin()
            * mid
            * 2.5;

        let (px1, py1, scale1) = project(x1, y + vertical_wave, z1);
        let (px2, py2, scale2) = project(x2, y - vertical_wave, z2);

        let depth1 = ((z1 / radius + 1.0) * 0.5).clamp(0.0, 1.0);
        let depth2 = ((z2 / radius + 1.0) * 0.5).clamp(0.0, 1.0);

        let brightness1 = 0.35 + depth1 * 0.65;
        let brightness2 = 0.35 + depth2 * 0.65;

        let col1 = Color::Rgb(
            (20.0 + brightness1 * 20.0) as u8,
            (100.0 + brightness1 * 155.0) as u8,
            255,
        );

        let col2 = Color::Rgb(
            255,
            (30.0 + brightness2 * 90.0) as u8,
            (110.0 + brightness2 * 145.0) as u8,
        );

        if let Some((ox, oy)) = prev_a_glow {
            draw_line(
                canvas,
                w,
                h,
                ox,
                oy,
                px1,
                py1,
                Color::Rgb(0, 45, 100),
            );
        }

        if let Some((ox, oy)) = prev_b_glow {
            draw_line(
                canvas,
                w,
                h,
                ox,
                oy,
                px2,
                py2,
                Color::Rgb(100, 0, 65),
            );
        }

        if let Some((ox, oy)) = prev_a {
            draw_line(canvas, w, h, ox, oy, px1, py1, col1);
        }

        if let Some((ox, oy)) = prev_b {
            draw_line(canvas, w, h, ox, oy, px2, py2, col2);
        }

        if i % 3 == 0 {
            let flash = (t * 7.0 + p * 45.0).sin().abs();
            let energy = (flash + treble * 0.7).clamp(0.0, 1.0);

            let cross_color = Color::Rgb(
                (50.0 + energy * 120.0) as u8,
                (70.0 + energy * 100.0) as u8,
                (130.0 + energy * 125.0) as u8,
            );

            draw_line(
                canvas,
                w,
                h,
                px1,
                py1,
                px2,
                py2,
                cross_color,
            );

            if i % 9 == 0 {
                let mx = (px1 + px2) / 2;
                let my = (py1 + py2) / 2;

                plot(canvas, w, h, mx, my, Color::White);
                plot(
                    canvas,
                    w,
                    h,
                    mx + 1,
                    my,
                    Color::Rgb(80, 200, 255),
                );
            }

            let pulse = (t * 5.0 - p * 20.0).sin() * 0.5 + 0.5;

            if pulse > 0.72 {
                let q = pulse;

                let ex = px1 as f64 + (px2 - px1) as f64 * q;
                let ey = py1 as f64 + (py2 - py1) as f64 * q;

                plot(
                    canvas,
                    w,
                    h,
                    ex as i32,
                    ey as i32,
                    Color::White,
                );
            }
        }

        let node_color1 = if treble > 0.65 && i % 5 == 0 {
            Color::White
        } else {
            col1
        };

        let node_color2 = if treble > 0.65 && i % 5 == 0 {
            Color::White
        } else {
            col2
        };

        plot(canvas, w, h, px1, py1, node_color1);
        plot(canvas, w, h, px2, py2, node_color2);

        if i % 2 == 0 {
            plot(
                canvas,
                w,
                h,
                px1 + 1,
                py1,
                Color::Rgb(0, 80, 140),
            );

            plot(
                canvas,
                w,
                h,
                px2 - 1,
                py2,
                Color::Rgb(130, 0, 90),
            );
        }

        prev_a = Some((px1, py1));
        prev_b = Some((px2, py2));

        prev_a_glow = Some((px1, py1));
        prev_b_glow = Some((px2, py2));

        if i % 12 == 0 {
            let side_angle = wave + t * 2.0;

            let sx = cx + side_angle.cos() * radius * 1.65;
            let sy = cy + y * 0.75;

            plot(
                canvas,
                w,
                h,
                sx as i32,
                sy as i32,
                Color::Rgb(80, 180, 255),
            );
        }

        if scale1 > scale2 && i % 6 == 0 {
            plot(
                canvas,
                w,
                h,
                px1,
                py1 - 1,
                Color::White,
            );
        } else if scale2 > scale1 && i % 6 == 0 {
            plot(
                canvas,
                w,
                h,
                px2,
                py2 - 1,
                Color::White,
            );
        }
    }

    for i in 0..90 {
        let seed = i as f64;

        let angle = seed * 2.399 + t * (0.3 + mid);
        let orbit = radius * (1.4 + (seed * 1.7).sin().abs() * 0.9);

        let x = cx + angle.cos() * orbit;
        let y = cy
            + (seed * 0.73 + t * 0.6).sin() * max_h;

        let pulse = (t * 4.0 + seed).sin() * 0.5 + 0.5;

        if pulse > 0.25 {
            let color = if i % 3 == 0 {
                Color::Rgb(100, 180, 255)
            } else if i % 3 == 1 {
                Color::Rgb(255, 70, 180)
            } else {
                Color::Rgb(80, 255, 220)
            };

            plot(canvas, w, h, x as i32, y as i32, color);

            if pulse > 0.8 {
                plot(
                    canvas,
                    w,
                    h,
                    x as i32 + 1,
                    y as i32,
                    Color::White,
                );
            }
        }
    }

    if bass > 0.12 {
        let shock_r = radius * (1.7 + bass * 1.5);
        let segments = 180;

        for i in 0..segments {
            let a = i as f64 / segments as f64 * tau + t;

            let pulse = (t * 4.0).sin() * 0.5 + 0.5;

            let r = shock_r + (a * 8.0 + t * 5.0).sin() * 2.0;

            let x = cx + a.cos() * r;
            let y = cy + a.sin() * r * 0.25;

            plot(
                canvas,
                w,
                h,
                x as i32,
                y as i32,
                Color::Rgb(
                    (20.0 + pulse * 40.0) as u8,
                    (100.0 + pulse * 80.0) as u8,
                    (180.0 + pulse * 75.0) as u8,
                ),
            );
        }
    }

    let core_r = 3.0 + bass * 5.0;

    for ring in 0..4 {
        let r = core_r + ring as f64 * 2.0;
        let segments = 64;

        for i in 0..segments {
            let a = i as f64 / segments as f64 * tau + t * (1.0 + ring as f64 * 0.2);

            let pulse = (t * 5.0 + ring as f64).sin() * 0.5 + 0.5;

            let x = cx + a.cos() * r;
            let y = cy + a.sin() * r * 0.55;

            plot(
                canvas,
                w,
                h,
                x as i32,
                y as i32,
                Color::Rgb(
                    (100.0 + pulse * 100.0) as u8,
                    (100.0 + pulse * 120.0) as u8,
                    255,
                ),
            );
        }
    }

    plot(canvas, w, h, cx as i32, cy as i32, Color::White);
    plot(canvas, w, h, cx as i32 + 1, cy as i32, Color::Rgb(120, 220, 255));
    plot(canvas, w, h, cx as i32 - 1, cy as i32, Color::Rgb(255, 100, 220));
}

//===Багряный глаз (Gothic Final Edition)===
pub fn draw_crimson_eye(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    use std::f64::consts::TAU;

    if w < 20 || h < 20 {
        return;
    }

    let wf = w as f64;
    let hf = h as f64;

    let cx = wf * 0.5;
    let cy = hf * 0.47;

    let rx = wf * 0.43;
    let ry = hf * 0.34;

    let energy = bass.clamp(0.0, 1.0);
    let mids = mid.clamp(0.0, 1.0);
    let highs = treble.clamp(0.0, 1.0);

    let clamp_color = |v: f64| -> u8 {
        v.clamp(0.0, 255.0) as u8
    };

    const PHI: f64 = 1.618033988749895;
    const GOLDEN_ANGLE: f64 = 2.399963229728653;

    // ============================================================
    // NOISE / FBM
    // ============================================================

    let noise2d = |x: f64, y: f64| -> f64 {
        let n = (x * 12.9898 + y * 78.233).sin() * 43758.5453;
        n - n.floor()
    };

    let fbm = |x: f64, y: f64| -> f64 {
        let mut value = 0.0;
        let mut amplitude = 0.5;
        let mut frequency = 1.0;

        for _ in 0..4 {
            value += amplitude * noise2d(
                x * frequency,
                y * frequency,
            );

            frequency *= 2.0;
            amplitude *= 0.5;
        }

        value
    };

    let smoothstep = |a: f64, b: f64, x: f64| -> f64 {
        let v = ((x - a) / (b - a)).clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };

    // ============================================================
    // AUDIO REACTION
    // ============================================================

    let pulse = (t * 3.0).sin() * 0.5 + 0.5;
    let heartbeat = (t * 7.0).sin().abs();

    let look_x = (t * 0.55).sin() * 0.13;
    let look_y = (t * 0.72).cos() * 0.08;

    let ix = cx + look_x * rx;
    let iy = cy + look_y * ry;

    // Размер радужки
    let iris_r = ry * (0.83 + pulse * 0.015 + energy * 0.035);

    // Зрачок расширяется от баса
    let pupil_r = iris_r * (
        0.34 + energy * 0.23 + heartbeat * 0.025
    );

    // ============================================================
    // BLINK
    // ============================================================

    let blink_cycle = t.rem_euclid(6.7);

    let blink = if blink_cycle > 6.35 {
        let p = (blink_cycle - 6.35) / 0.35;
        (1.0 - (p * 2.0 - 1.0).abs()).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let squint = if energy > 0.72 {
        (energy - 0.72) * 0.55 * (t * 12.0).sin().abs()
    } else {
        0.0
    };

    let lid_close = (blink + squint).clamp(0.0, 0.92);

    // ============================================================
    // 1. ABYSS BACKGROUND
    // ============================================================

    for y in 0..h {
        for x in 0..w {
            let dx = (x as f64 - cx) / (wf * 0.58);
            let dy = (y as f64 - cy) / (hf * 0.65);

            let dist = (dx * dx + dy * dy).sqrt();

            let vignette = (1.0 - dist * 0.72).clamp(0.0, 1.0);

            let fog = fbm(
                x as f64 * 0.035 + t * 0.10,
                y as f64 * 0.035 - t * 0.07,
            );

            let nebula = fbm(
                x as f64 * 0.018 - t * 0.045,
                y as f64 * 0.025 + t * 0.035,
            );

            let cloud = smoothstep(0.32, 0.78, fog);

            let mut r = 5.0 + vignette * 12.0;
            let mut g = 1.0 + vignette * 2.0;
            let mut b = 8.0 + vignette * 13.0;

            r += cloud * 30.0 * (0.5 + energy);
            g += cloud * 2.0;
            b += cloud * 28.0;

            r += nebula * 14.0;
            b += nebula * 30.0;

            // Далёкие энергетические полосы
            let cosmic_wave = (
                dy * 13.0
                + (dx * 5.0 + t * 0.3).sin() * 2.0
                + t * 0.2
            ).sin();

            if cosmic_wave > 0.94 && dist > 0.7 {
                r += 25.0;
                b += 35.0;
            }

            // Зерно
            let hash = (
                x.wrapping_mul(73856093)
                ^ y.wrapping_mul(19349663)
            ) as u32;

            let grain = (hash % 100) as f64 / 100.0;

            r += grain * 3.0;
            b += grain * 4.0;

            plot(
                canvas, w, h,
                x as i32, y as i32,
                Color::Rgb(
                    clamp_color(r),
                    clamp_color(g),
                    clamp_color(b),
                ),
            );
        }
    }

    // ============================================================
    // 2. OUTER AURA
    // ============================================================

    for i in 0..900 {
        let seed = i as f64;

        let angle = seed * GOLDEN_ANGLE + t * 0.12;

        let radius = 0.72
            + (seed * 0.17).sin().abs() * 0.48;

        let wave = (angle * 5.0 + t * 1.8).sin();

        let px = cx + angle.cos() * rx * radius;
        let py = cy + angle.sin() * ry * radius;

        let glow = (0.5 + wave * 0.5)
            * (0.35 + energy * 0.9);

        let color = if i % 11 == 0 && energy > 0.45 {
            Color::Rgb(255, 75, 105)
        } else {
            Color::Rgb(
                clamp_color(45.0 + glow * 100.0),
                clamp_color(3.0 + glow * 7.0),
                clamp_color(35.0 + glow * 75.0),
            )
        };

        plot_f64(canvas, w, h, px, py, color);
    }

    // ============================================================
    // 3. ORBITAL RINGS
    // ============================================================

    for ring in 0..5 {
        let rf = ring as f64;

        let radius = 0.98 + rf * 0.105;

        let rotation = t * (0.15 + rf * 0.075)
            * if ring % 2 == 0 { 1.0 } else { -1.0 };

        let segments = 320;

        for i in 0..segments {
            let angle = i as f64 / segments as f64 * TAU;

            let distortion = (
                angle * (5.0 + rf * 2.0)
                + t * 1.4
                + rf
            ).sin() * (0.012 + energy * 0.025);

            let r = radius + distortion;

            let a = angle + rotation;

            let px = cx + a.cos() * rx * r;
            let py = cy + a.sin() * ry * r;

            let shimmer = (
                angle * 17.0 - t * 3.0 + rf
            ).sin().abs();

            let brightness = 35.0 + shimmer * 100.0
                + energy * 65.0;

            let color = if shimmer > 0.93 {
                Color::Rgb(255, 70, 115)
            } else {
                Color::Rgb(
                    clamp_color(brightness),
                    clamp_color(5.0 + shimmer * 12.0),
                    clamp_color(35.0 + shimmer * 65.0),
                )
            };

            plot_f64(canvas, w, h, px, py, color);
        }
    }

    // ============================================================
    // 4. EYE BODY / EYELIDS
    // ============================================================

    for x in 0..w {
        let px = x as f64;

        let nx = (px - cx) / rx;

        if nx.abs() > 1.0 {
            continue;
        }

        let shape = (1.0 - nx * nx).max(0.0).sqrt();

        let upper_wave = (nx * 3.0 + t * 0.25).sin() * 0.012;

        let y_top = cy
            - ry * shape * (1.0 - lid_close)
            + upper_wave * ry;

        let y_bottom = cy
            + ry * shape * 0.8 * (1.0 - lid_close);

        let start = (y_top - 5.0) as i32;
        let end = (y_bottom + 5.0) as i32;

        for y in start..=end {
            if y < 0 || y >= h as i32 {
                continue;
            }

            let py = y as f64;

            if py < y_top || py > y_bottom {
                let d = if py < y_top {
                    y_top - py
                } else {
                    py - y_bottom
                };

                if d < 5.0 {
                    let glow = 1.0 - d / 5.0;

                    plot(
                        canvas, w, h,
                        x as i32, y,
                        Color::Rgb(
                            clamp_color(18.0 + glow * 65.0),
                            0,
                            clamp_color(glow * 12.0),
                        ),
                    );
                }

                continue;
            }

            let dx = px - ix;
            let dy = py - iy;

            let iris_dist = (dx * dx + dy * dy).sqrt();

            let angle = dy.atan2(dx);
            let radial = iris_dist / iris_r;

            // 3D sphere lighting
            let nx3 = dx / ry;
            let ny3 = dy / ry;

            let nz3 = (
                1.0 - (nx3 * nx3 + ny3 * ny3).min(0.99)
            ).sqrt();

            let light = (
                nx3 * -0.48
                + ny3 * -0.55
                + nz3 * 0.85
            ).max(0.0);

            // ----------------------------------------------------
            // IRIS
            // ----------------------------------------------------

            if iris_dist < iris_r {
                let limbal = if radial > 0.91 {
                    0.38
                } else {
                    1.0
                };

                // Радиальная турбулентность
                let warp = fbm(
                    angle * 3.0 + t * 0.12,
                    radial * 7.0 - t * 0.2,
                );

                // Золотая спираль
                let spiral = (
                    angle
                    + warp * 0.65
                    - radial * GOLDEN_ANGLE * 7.0 * PHI
                    + t * 0.25
                ).sin() * 0.5 + 0.5;

                // Волокна радужки
                let fibers = (
                    angle * 39.0
                    + radial * 11.0
                    + warp * 8.0
                    + t * 0.15
                ).sin().abs();

                let fine_fibers = (
                    angle * 91.0
                    - radial * 23.0
                    + t * 0.4
                ).sin().abs();

                // Несколько энергетических слоёв
                let radial_wave = (
                    radial * 32.0
                    + angle * 5.0
                    - t * 1.7
                ).sin() * 0.5 + 0.5;

                let inner_glow = (
                    1.0 - (radial / 0.84).powf(2.0)
                ).max(0.0);

                let ring_glow = (
                    1.0 - ((radial - 0.73) / 0.12).abs()
                ).clamp(0.0, 1.0);

                let energy_glow = radial_wave
                    * (0.35 + energy * 0.9);

                let r = (
                    42.0
                    + spiral * 85.0
                    + fibers * 55.0
                    + fine_fibers * 25.0
                    + inner_glow * 70.0
                    + ring_glow * 65.0
                    + energy_glow * 45.0
                    + light * 55.0
                ) * limbal;

                let g = (
                    2.0
                    + spiral * 8.0
                    + ring_glow * 12.0
                    + light * 9.0
                ) * limbal;

                let b = (
                    8.0
                    + spiral * 25.0
                    + fine_fibers * 16.0
                    + ring_glow * 50.0
                    + light * 22.0
                ) * limbal;

                plot(
                    canvas, w, h,
                    x as i32, y,
                    Color::Rgb(
                        clamp_color(r),
                        clamp_color(g),
                        clamp_color(b),
                    ),
                );

                // Светящиеся волокна
                if fibers > 0.92 && radial > 0.25 && radial < 0.9 {
                    plot(
                        canvas, w, h,
                        x as i32, y,
                        Color::Rgb(255, 65, 95),
                    );
                }

                // Внешний электрический ободок
                if ring_glow > 0.91 && radial > 0.6 {
                    plot(
                        canvas, w, h,
                        x as i32, y,
                        Color::Rgb(255, 105, 150),
                    );
                }

                // ------------------------------------------------
                // PUPIL
                // ------------------------------------------------

                if iris_dist < pupil_r {
                    let pupil_edge = pupil_r - iris_dist;

                    let edge_glow = smoothstep(
                        0.0,
                        pupil_r * 0.15,
                        pupil_edge,
                    );

                    let hl = (
                        (px - (ix - pupil_r * 0.3)).powi(2)
                        + (py - (iy - pupil_r * 0.4)).powi(2)
                    ).sqrt() < pupil_r * 0.19;

                    let reflected = (
                        (px - ix).powi(2)
                        + (py - iy).powi(2)
                    ).sqrt() < pupil_r * 0.68
                        && py > iy + pupil_r * 0.15;

                    let pupil_r_color = 1.0 + (1.0 - edge_glow) * 30.0;

                    let mut pr = pupil_r_color;
                    let mut pg = 0.0;
                    let mut pb = 3.0;

                    if reflected {
                        pr = 65.0 + energy * 75.0;
                        pg = 3.0;
                        pb = 20.0;
                    }

                    if hl {
                        pr = 255.0;
                        pg = 225.0;
                        pb = 240.0;
                    }

                    plot(
                        canvas, w, h,
                        x as i32, y,
                        Color::Rgb(
                            clamp_color(pr),
                            clamp_color(pg),
                            clamp_color(pb),
                        ),
                    );
                }
            }

            // ----------------------------------------------------
            // SCLERA / CAPILLARIES
            // ----------------------------------------------------

            else {
                let vein_a = fbm(
                    angle * 4.0,
                    radial * 9.0 + t * 0.12,
                );

                let vein_b = fbm(
                    angle * 9.0 + 5.0,
                    radial * 17.0 - t * 0.17,
                );

                let veins = vein_a * 0.65 + vein_b * 0.35;

                let vein_intensity = smoothstep(
                    0.47,
                    0.68,
                    veins,
                );

                let flesh = (
                    1.0 - ((radial - 1.35) / 0.7).abs()
                ).clamp(0.0, 1.0);

                let mut r = 20.0 + light * 65.0;
                let mut g = 18.0 + light * 28.0;
                let mut b = 27.0 + light * 40.0;

                r += vein_intensity * 165.0;
                g -= vein_intensity * 14.0;
                b -= vein_intensity * 18.0;

                r += flesh * 18.0;

                // Музыкальные вспышки
                if energy > 0.72 {
                    let hash = (
                        (x as u32).wrapping_mul(13)
                        ^ (y as u32).wrapping_mul(7)
                    ) % 100;

                    if hash < (energy * 12.0) as u32 {
                        r = 255.0;
                        g = 20.0;
                        b = 40.0;
                    }
                }

                plot(
                    canvas, w, h,
                    x as i32, y,
                    Color::Rgb(
                        clamp_color(r),
                        clamp_color(g),
                        clamp_color(b),
                    ),
                );
            }
        }

        // --------------------------------------------------------
        // EYELID OUTLINE
        // --------------------------------------------------------

        let top_y = y_top as i32;
        let bottom_y = y_bottom as i32;

        for k in -1..=2 {
            plot(
                canvas, w, h,
                x as i32, top_y + k,
                Color::Rgb(3, 0, 4),
            );
        }

        plot(
            canvas, w, h,
            x as i32, top_y - 1,
            Color::Rgb(105, 8, 35),
        );

        plot(
            canvas, w, h,
            x as i32, bottom_y,
            Color::Rgb(75, 5, 30),
        );

        // Ресницы
        if blink < 0.5 && x % 3 == 0 && shape > 0.25 {
            let lash_len = 2 + (highs * 5.0) as i32;

            for l in 1..=lash_len {
                let lx = x as i32 - l / 2;
                let ly = top_y - l;

                plot(
                    canvas, w, h,
                    lx, ly,
                    Color::Rgb(25, 0, 12),
                );
            }
        }
    }

    // ============================================================
    // 5. IRIS ORNAMENTS / ROTATING GEARS
    // ============================================================

    for ring in 0..3 {
        let rf = ring as f64;

        let radius = iris_r * (0.47 + rf * 0.17);

        let rotation = t * (0.3 + rf * 0.25)
            * if ring % 2 == 0 { 1.0 } else { -1.0 };

        let count = 72 + ring * 24;

        for i in 0..count {
            let angle = i as f64 / count as f64 * TAU
                + rotation;

            let wobble = (angle * 7.0 + t * 2.0).sin()
                * (0.7 + energy * 1.4);

            let r = radius + wobble;

            let px = ix + angle.cos() * r;
            let py = iy + angle.sin() * r * 0.84;

            let bright = (angle * 11.0 + t * 4.0).sin().abs();

            let color = if bright > 0.91 {
                Color::Rgb(255, 180, 195)
            } else {
                Color::Rgb(
                    155,
                    clamp_color(5.0 + bright * 15.0),
                    clamp_color(35.0 + bright * 70.0),
                )
            };

            plot_f64(canvas, w, h, px, py, color);
        }
    }

    // ============================================================
    // 6. ENERGY RAYS
    // ============================================================

    let ray_count = 24;

    for i in 0..ray_count {
        let seed = i as f64;

        let angle = seed / ray_count as f64 * TAU
            + t * 0.16;

        let pulse_ray = (
            angle * 7.0 + t * 4.0
        ).sin().abs();

        let length = iris_r * (
            0.08 + pulse_ray * 0.12 + energy * 0.2
        );

        let start_r = iris_r * 0.78;

        let x0 = ix + angle.cos() * start_r;
        let y0 = iy + angle.sin() * start_r;

        let x1 = ix + angle.cos() * (start_r + length);
        let y1 = iy + angle.sin() * (start_r + length);

        if pulse_ray > 0.55 || energy > 0.75 {
            draw_line_f64(
                canvas, w, h,
                x0, y0, x1, y1,
                Color::Rgb(255, 45, 75),
            );
        }
    }

    // ============================================================
    // 7. ELECTRIC ARCS
    // ============================================================

    for arc in 0..7 {
        let seed = arc as f64;

        let active = (
            t * (2.5 + seed * 0.3) + seed * 4.2
        ).sin().abs();

        if active < 0.62 && energy < 0.78 {
            continue;
        }

        let base_angle = seed * GOLDEN_ANGLE + t * 0.2;

        let radius = iris_r * (
            0.76 + (seed * 1.7).sin() * 0.035
        );

        let segments = 12;

        let mut previous_x = ix + base_angle.cos() * radius;
        let mut previous_y = iy + base_angle.sin() * radius;

        for step in 1..=segments {
            let p = step as f64 / segments as f64;

            let angle = base_angle + p * 0.7;

            let jitter = (
                p * 38.0 + t * 12.0 + seed
            ).sin() * (2.0 + energy * 6.0);

            let r = radius + jitter;

            let x = ix + angle.cos() * r;
            let y = iy + angle.sin() * r;

            draw_line_f64(
                canvas, w, h,
                previous_x, previous_y,
                x, y,
                Color::Rgb(255, 55, 100),
            );

            previous_x = x;
            previous_y = y;
        }

        plot_f64(
            canvas, w, h,
            previous_x, previous_y,
            Color::Rgb(255, 210, 225),
        );
    }

    // ============================================================
    // 8. FLOATING PARTICLES / GOLDEN SPIRAL
    // ============================================================

    for i in 0..300 {
        let seed = i as f64;

        let angle = seed * GOLDEN_ANGLE
            + t * (0.18 + (seed % 7.0) * 0.055);

        let radius = (
            (seed * 0.21).sin().abs() * 0.48
            + 0.45
        ) * rx;

        let px = cx + angle.cos() * radius;
        let py = cy + angle.sin() * radius * 0.62;

        let shimmer = (
            t * (2.0 + seed % 5.0)
            + seed * 2.0
        ).sin().abs();

        let bright = shimmer * (0.4 + highs * 0.8);

        let color = if i % 17 == 0 && energy > 0.5 {
            Color::Rgb(255, 105, 130)
        } else {
            Color::Rgb(
                clamp_color(55.0 + bright * 150.0),
                clamp_color(5.0 + bright * 15.0),
                clamp_color(40.0 + bright * 100.0),
            )
        };

        plot_f64(canvas, w, h, px, py, color);

        // Маленький хвост частиц
        if i % 9 == 0 {
            plot_f64(
                canvas, w, h,
                px - angle.cos() * 2.0,
                py - angle.sin() * 2.0,
                Color::Rgb(75, 5, 35),
            );
        }
    }

    // ============================================================
    // 9. BLOOD VESSELS OUTSIDE THE EYE
    // ============================================================

    for i in 0..32 {
        let seed = i as f64;

        let angle = seed * GOLDEN_ANGLE;

        let start_x = cx + angle.cos() * rx * 0.88;
        let start_y = cy + angle.sin() * ry * 0.72;

        let direction = angle + (
            angle * 4.0 + t * 0.2
        ).sin() * 0.15;

        let length = 8.0
            + (seed * 2.3).sin().abs() * 18.0
            + energy * 12.0;

        let mut px = start_x;
        let mut py = start_y;

        for step in 0..12 {
            let p = step as f64 / 12.0;

            let wave = (
                p * 12.0 + seed + t * 0.5
            ).sin() * 2.0;

            let nx = start_x
                + direction.cos() * length * p
                + wave;

            let ny = start_y
                + direction.sin() * length * p;

            draw_line_f64(
                canvas, w, h,
                px, py, nx, ny,
                Color::Rgb(105, 5, 30),
            );

            px = nx;
            py = ny;
        }

        // Ветвление сосудов
        if i % 3 == 0 {
            let branch_angle = direction + 0.55;

            draw_line_f64(
                canvas, w, h,
                px, py,
                px + branch_angle.cos() * 9.0,
                py + branch_angle.sin() * 9.0,
                Color::Rgb(75, 3, 25),
            );
        }
    }

    // ============================================================
    // 10. CRAWLING PARASITES
    // ============================================================

    for i in 0..30 {
        let seed = i as f64;

        let angle = seed * GOLDEN_ANGLE
            + t * (0.2 + seed % 3.0 * 0.08);

        let radius = iris_r * (
            1.04 + (seed * 0.4).sin().abs() * 0.25
        );

        let px = ix + angle.cos() * radius;
        let py = iy + angle.sin() * radius * 0.82;

        let nx = (px - cx) / rx;
        let ny = (py - cy) / ry;

        if nx.abs() < 0.92 && ny.abs() < 0.72 {
            let wiggle = (t * 7.0 + seed * 3.0).sin();

            plot_f64(
                canvas, w, h,
                px, py,
                Color::Rgb(12, 2, 8),
            );

            draw_line_f64(
                canvas, w, h,
                px, py,
                px + wiggle * 2.0,
                py + 3.0,
                Color::Rgb(65, 4, 20),
            );

            if highs > 0.55 && i % 3 == 0 {
                plot_f64(
                    canvas, w, h,
                    px, py,
                    Color::Rgb(180, 15, 35),
                );
            }
        }
    }

    // ============================================================
    // 11. BLOOD TEARS
    // ============================================================

    let tear_count = 2 + (energy * 7.0) as usize;

    for i in 0..tear_count {
        let seed = i as f64;

        let offset = (
            seed * 13.7 + t * 0.08
        ).sin().abs();

        let start_x = cx - rx * 0.88 + offset * rx * 1.76;

        let nx = (start_x - cx) / rx;
        let shape = (1.0 - nx * nx).max(0.0).sqrt();

        let y_start = cy + ry * shape * 0.8;

        let max_len = 18.0 + energy * 45.0;

        for step in 0..max_len as usize {
            let p = step as f64 / max_len;

            let wave = (
                p * 10.0 + t * 2.0 + seed
            ).sin() * (1.0 + energy * 2.0);

            let px = start_x + wave;
            let py = y_start + step as f64;

            if py >= hf {
                break;
            }

            let fade = 1.0 - p;

            let red = 80.0 + fade * 175.0;

            plot_f64(
                canvas, w, h,
                px, py,
                Color::Rgb(
                    clamp_color(red),
                    clamp_color(energy * 8.0),
                    clamp_color(energy * 15.0),
                ),
            );

            if step % 4 == 0 {
                plot_f64(
                    canvas, w, h,
                    px + 1.0, py,
                    Color::Rgb(120, 0, 20),
                );
            }
        }
    }

    // ============================================================
    // 12. BOTTOM BLOOD POOL
    // ============================================================

    let pool_height = (
        hf * 0.08 * (0.2 + energy)
    ).clamp(1.0, hf) as usize;

    for y in h.saturating_sub(pool_height)..h {
        for x in 0..w {
            let wave = (
                x as f64 * 0.1 + t * 3.0
            ).sin() * (1.0 + energy * 3.0);

            if (h - y) as f64 > wave.abs() + 1.0 {
                let alpha = (
                    1.0 - (h - y) as f64 / pool_height as f64
                ).clamp(0.0, 1.0);

                let r = 35.0 + alpha * 110.0;

                let highlight = if wave > 1.5 {
                    65.0
                } else {
                    0.0
                };

                plot(
                    canvas, w, h,
                    x as i32, y as i32,
                    Color::Rgb(
                        clamp_color(r + highlight),
                        0,
                        clamp_color(alpha * 12.0),
                    ),
                );
            }
        }
    }

    // ============================================================
    // 13. FINAL HEARTBEAT FLASH
    // ============================================================

    if energy > 0.82 {
        let flash = (
            (t * 9.0).sin().abs() * energy
        ).powf(3.0);

        if flash > 0.45 {
            for i in 0..100 {
                let angle = i as f64 / 100.0 * TAU;

                let radius = rx * (0.96 + flash * 0.08);

                let px = cx + angle.cos() * radius;
                let py = cy + angle.sin() * ry * 0.85;

                plot_f64(
                    canvas, w, h,
                    px, py,
                    Color::Rgb(255, 45, 85),
                );
            }
        }
    }

    // ============================================================
    // 14. AUDIO-REACTIVE HIGHLIGHTS
    // ============================================================

    // Вспышки от средних частот
    if mids > 0.55 {
        for i in 0..18 {
            let angle = i as f64 / 18.0 * TAU + t * 0.4;

            let radius = iris_r * 1.12;

            let px = cx + angle.cos() * radius;
            let py = cy + angle.sin() * radius * 0.85;

            plot_f64(
                canvas, w, h,
                px, py,
                Color::Rgb(
                    clamp_color(120.0 + mids * 120.0),
                    8,
                    45,
                ),
            );
        }
    }

    // Вспышки от высоких частот
    if highs > 0.65 {
        for i in 0..40 {
            let seed = i as f64;

            let angle = seed * GOLDEN_ANGLE + t * 2.0;

            let radius = iris_r * (
                1.0 + (seed * 0.7).sin().abs() * 0.5
            );

            let px = cx + angle.cos() * radius;
            let py = cy + angle.sin() * radius * 0.8;

            plot_f64(
                canvas, w, h,
                px, py,
                Color::Rgb(255, 90, 135),
            );
        }
    }
}
 