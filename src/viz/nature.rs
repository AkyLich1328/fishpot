use ratatui::{layout::Rect, style::{Color, Style}, text::{Line, Span}, widgets::Paragraph, Frame};
use super::helpers::*;

//===Поезд====
pub fn render_train(f: &mut Frame, area: Rect, t: f64, bass: f64, _mid: f64, treble: f64) {
    let width = area.width as usize;
    let height = area.height as usize;
    let sky_bg = Color::Rgb(5, 5, 20);
    let mut grid = vec![vec![(' ', sky_bg); width]; height];
    let ground_y = height.saturating_sub(1);
    let rail_y = height.saturating_sub(2);
    let sky_height = ground_y.saturating_sub(1);

    let speed = t * 20.0 * (1.0 + bass * 2.0);
    let offset = (speed as usize) % 4;

    for x in 0..width {
        grid[ground_y][x] = ('_', Color::Rgb(30, 30, 30));
        if (x + offset) % 4 == 0 {
            grid[rail_y][x] = ('|', Color::Rgb(100, 50, 0));
        } else {
            grid[rail_y][x] = ('=', Color::Rgb(100, 100, 100));
        }
    }

    for i in 0..250 {
        let base_x = (i * 37) % width;
        let base_y = (i * 73) % sky_height.max(1);
        let twinkle = (t * 2.5 + i as f64 * 0.5).sin();
        let threshold = if treble > 0.5 { -0.5 } else { 0.3 };
        if twinkle > threshold {
            let (ch, col) = if twinkle > 0.8 {
                ('*', Color::White)
            } else if twinkle > 0.4 {
                ('+', Color::Rgb(200, 200, 255))
            } else {
                ('.', Color::Rgb(100, 100, 150))
            };
            grid[base_y][base_x] = (ch, col);
        }
    }

    let cloud_speed = t * 0.5 * (1.0 + bass * 0.5);
    for y in 0..(sky_height / 2) {
        for x in 0..width {
            let xf = x as f64;
            let yf = y as f64;
            let noise = (xf * 0.05 + cloud_speed).sin()
                + (xf * 0.02 - cloud_speed * 0.5).cos()
                + (yf * 0.1 + cloud_speed * 0.2).sin();
            if noise > 1.3 {
                let ch = if noise > 1.8 {
                    '~'
                } else if noise > 1.5 {
                    '-'
                } else {
                    '.'
                };
                let cloud_col = if bass > 0.6 {
                    Color::Rgb(60, 60, 100)
                } else {
                    Color::Rgb(30, 30, 50)
                };
                grid[y][x] = (ch, cloud_col);
            }
        }
    }

    let train = [
        "           (oo) ( ) ( ) ( )",
        "            (  )   (  )  ( )",
        "            (      )  (  )",
        "      __________________ ",
        "     /  __  __  __  __  |",
        "    |  |  ||  ||  ||  | |",
        "    |  |__||__||__||__| |",
        " ___|___________________|_ ",
        "|   |    -       -      | \\",
        "|___|___________________|__|",
        "  O   O    O   O   O    O  O",
    ];

    let train_width = train[0].len();
    let train_x = (width.saturating_sub(train_width) / 2) as i32;
    let train_y = (height.saturating_sub(13)) as i32;

    for (y_idx, row) in train.iter().enumerate() {
        for (x_idx, ch) in row.chars().enumerate() {
            let px = train_x + x_idx as i32;
            let py = train_y + y_idx as i32;
            if px >= 0 && px < width as i32 && py >= 0 && py < height as i32 && ch != ' ' {
                let col = if ch == 'O' {
                    Color::Rgb(255, 200, 0)
                } else if ch == '_' || ch == '|' || ch == '/' || ch == '\\' {
                    Color::Rgb(120, 80, 40)
                } else {
                    Color::Rgb(180, 180, 180)
                };
                grid[py as usize][px as usize] = (ch, col);
            }
        }
    }

    let smoke_start_x = train_x + 10;
    let smoke_start_y = train_y;

    for i in 0..40 {
        let phase = (t * 4.0 + i as f64 * 1.5) % 30.0;
        let px = smoke_start_x - (phase * 1.2) as i32;
        let py = smoke_start_y - phase as i32;
        if px >= 0 && px < width as i32 && py >= 0 && py < height as i32 {
            let ch = if phase < 5.0 {
                'o'
            } else if phase < 15.0 {
                'O'
            } else {
                '@'
            };
            let col = if bass > 0.4 {
                Color::White
            } else {
                Color::Rgb(150, 150, 150)
            };
            grid[py as usize][px as usize] = (ch, col);
        }
    }

    let beam_x = train_x + train_width as i32 - 2;
    let beam_y = train_y + 7;

    for i in 0..15 {
        let px = beam_x + i;
        if px >= 0 && px < width as i32 {
            if treble > 0.3 || i % 2 == 0 {
                grid[beam_y as usize][px as usize] = ('-', Color::Rgb(255, 255, 150));
            }
        }
    }

    let mut lines = Vec::new();
    for y in 0..height {
        let mut spans = Vec::new();
        for x in 0..width {
            let (ch, col) = grid[y][x];
            spans.push(Span::styled(
                ch.to_string(),
                Style::default().fg(col).bg(sky_bg),
            ));
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), area);
}

//===Аквариум с шакальными рыбками====
pub fn render_aquarium(f: &mut Frame, area: Rect, t: f64, bass: f64, treble: f64) {
    let width = area.width as usize;
    let height = area.height as usize;
    let mut grid = vec![vec![(' ', Color::Reset); width]; height];

    for x in 0..width {
        if (x * 7) % 19 == 0 {
            let y_offset = (t * 2.0 + x as f64).sin() * 3.0;
            let max_h = (height as f64 * 0.25 + y_offset).max(0.0) as usize;
            for y in 0..max_h {
                if height > y {
                    let ch = if y % 3 == 0 { '^' } else { '|' };
                    grid[height - 1 - y][x] = (ch, Color::Rgb(0, 150, 50));
                }
            }
        }
    }

    let num_bubbles = 20 + (treble * 60.0) as usize;
    for i in 0..num_bubbles {
        let speed = 1.0 + (i % 5) as f64 * 0.5;
        let start_x = (i * 37) % width;
        let wobble = (t * 3.0 + i as f64 * 1.5).sin() * 2.0;
        let x = ((start_x as f64 + wobble) as i32).rem_euclid(width as i32) as usize;
        let y = height as f64 - ((t * speed * 3.0 + i as f64 * 10.0) % (height as f64 + 10.0));
        if y >= 0.0 && y < height as f64 {
            let ch = if y < height as f64 * 0.3 { 'O' } else { 'o' };
            let col = if treble > 0.6 {
                Color::White
            } else {
                Color::Rgb(150, 200, 255)
            };
            grid[y as usize][x] = (ch, col);
        }
    }

    let speed_mult = 1.0 + bass * 2.0;
    let fishes = [
        (10.0, 0.2, 3.0, "<º))))><", Color::Rgb(255, 150, 0)),
        (50.0, 0.6, -2.0, "<\\/\\\\<", Color::Rgb(0, 255, 255)),
        (80.0, 0.4, 4.0, "<[XX]<", Color::Rgb(255, 100, 255)),
        (30.0, 0.8, -1.5, "彡(((°<", Color::Rgb(100, 255, 150)),
    ];

    for (i, (start_x, start_y, vx, base_sym, color)) in fishes.iter().enumerate() {
        let travel = t * vx * speed_mult * 2.0;
        let mut x_float = start_x + travel;
        let screen_w = width as f64 + 20.0;
        x_float = x_float.rem_euclid(screen_w) - 10.0;
        let is_right = *vx > 0.0;
        let sym_str = if is_right {
            base_sym.to_string()
        } else {
            base_sym.chars().rev().collect::<String>()
        };
        let y_offset = (t * 0.8 + i as f64 * 1.5).sin() * 2.5;
        let y_float = start_y * height as f64 + y_offset;
        let sx = x_float as i32;
        let sy = y_float as i32;
        let is_tail_wag = (t * 8.0).sin() > 0.0;
        for (j, c) in sym_str.chars().enumerate() {
            let px = sx + j as i32;
            if px >= 0 && px < width as i32 && sy >= 0 && sy < height as i32 && c != ' ' {
                let drawn_char = if j == 0 && is_tail_wag {
                    if *vx > 0.0 {
                        '~'
                    } else {
                        '<'
                    }
                } else {
                    c
                };
                grid[sy as usize][px as usize] = (drawn_char, *color);
            }
        }
    }

    let mut lines = Vec::new();
    for y in 0..height {
        let mut spans = Vec::new();
        for x in 0..width {
            let (ch, fg) = grid[y][x];
            let wave = (x as f64 * 0.1 + t * 1.5).sin() * 0.5 + 0.5;
            let depth = y as f64 / height as f64;
            let r = (bass * 60.0).min(255.0) as u8;
            let g = (wave * 50.0 + bass * 80.0).min(255.0) as u8;
            let b = (100.0 + (1.0 - depth) * 50.0 + bass * 100.0).min(255.0) as u8;
            let bg_col = Color::Rgb(r, g, b);
            if ch == ' ' {
                spans.push(Span::styled(" ", Style::default().bg(bg_col)));
            } else {
                spans.push(Span::styled(
                    ch.to_string(),
                    Style::default().fg(fg).bg(bg_col),
                ));
            }
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), area);
}

//===Снежный Барс ЧАТ ГПТ РУЛИТС====
pub fn draw_cat(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    _mid: f64,
    treble: f64,
) {
    let (cx, cy) = (w as f64 / 2.0, h as f64 - 20.0);

    // 🎯 Коэффициент масштаба.
    // 0.5 — очень маленький, 1.0 — средний (как сейчас), 1.5 — огромный.
    let scale = 0.8;

    // 1. Фон: Вьюга и снег на полу
    for i in 0..300 {
        let speed = 15.0 + (i % 5) as f64 * 10.0;
        let x = (i as f64 * 37.0 - t * speed) % w as f64;
        let x = if x < 0.0 { x + w as f64 } else { x };
        let y = (i as f64 * 23.0 + t * 5.0) % h as f64;
        let col = if i % 3 == 0 {
            Color::White
        } else {
            Color::Rgb(100, 150, 200)
        };
        plot(canvas, w, h, x as i32, y as i32, col);
    }

    for x in 0..w as i32 {
        let wave = ((x as f64 * 0.05 + t * 1.5).sin() * 3.0).abs();
        let floor_y = (h as f64 - 4.0 - wave) as i32;
        for y in floor_y..h as i32 {
            if y >= 0 {
                let col = if y == floor_y {
                    Color::White
                } else {
                    Color::Rgb(150, 180, 220)
                };
                plot(canvas, w, h, x, y, col);
            }
        }
    }

    let bounce = (t * 3.0).sin() * 1.0 + bass * 3.0;

    // Ограничиваем циклы, чтобы не рисовать лишнего
    let cat_w = (100.0 * scale) as i32;
    let cat_h = (120.0 * scale) as i32;

    for y in -cat_h..cat_h {
        for x in -cat_w..cat_w {
            // Применяем масштаб и коррекцию Брайля (Y сжимается в 2 раза)
            let draw_y = (cy + (y as f64 * scale) * 0.5 + bounce) as i32;
            let draw_x = (cx + x as f64 * scale) as i32;

            // ==========================================
            // СЛОЙ 1: ТЕЛО
            // ==========================================
            let body_cy = 35.0; // Сдвинуто вниз
            let body_rx = 45.0;
            let body_ry = 40.0;
            let body_eq = (x as f64).powi(2) / (body_rx * body_rx)
                + ((y as f64 - body_cy).powi(2)) / (body_ry * body_ry);

            if body_eq <= 1.0 && y > -5 {
                let shade = if (y as f64) > body_cy {
                    Color::Rgb(160, 160, 170)
                } else {
                    Color::Rgb(220, 220, 230)
                };
                let col = if (x * 13 + y * 29).abs() % 47 < 3 {
                    Color::Rgb(140, 140, 150)
                } else {
                    shade
                };
                plot(canvas, w, h, draw_x, draw_y, col);
            }

            // ==========================================
            // СЛОЙ 2: ГОЛОВА (Круглая)
            // ==========================================
            let head_cy = -25.0;
            let head_rx = 55.0;
            let head_ry = 45.0;

            let head_eq = (x as f64).powi(2) / (head_rx * head_rx)
                + (y as f64 - head_cy).powi(2) / (head_ry * head_ry);

            if head_eq <= 1.0 {
                let is_spot = (x * 19 + y * 37).abs() % 59 < 4;
                let shade = if (x as f64) > 10.0 && (y as f64) > head_cy {
                    Color::Rgb(170, 170, 180)
                } else if head_eq > 0.85 {
                    Color::Rgb(180, 180, 190)
                } else {
                    Color::Rgb(250, 250, 255)
                };
                let col = if is_spot {
                    Color::Rgb(200, 200, 210)
                } else {
                    shade
                };
                plot(canvas, w, h, draw_x, draw_y, col);
            }

            // ==========================================
            // СЛОЙ 3: УШИ (Правильные треугольники)
            // ==========================================
            // Уши четко над головой
            if y > -85 && y < -40 {
                let progress = (y as f64 - (-85.0)) / 45.0;
                let ear_w = progress * 15.0;

                // Левое
                let ear_cx_l = -35.0;
                if (x as f64) > ear_cx_l - ear_w && (x as f64) < ear_cx_l + ear_w {
                    let is_inner = (x as f64) > ear_cx_l - ear_w + 3.0
                        && (x as f64) < ear_cx_l + ear_w - 3.0
                        && progress > 0.2;
                    let col = if is_inner {
                        Color::Rgb(255, 160, 190)
                    } else {
                        Color::Rgb(200, 200, 210)
                    };
                    plot(canvas, w, h, draw_x, draw_y, col);
                }
                // Правое
                let ear_cx_r = 35.0;
                if (x as f64) > ear_cx_r - ear_w && (x as f64) < ear_cx_r + ear_w {
                    let is_inner = (x as f64) > ear_cx_r - ear_w + 3.0
                        && (x as f64) < ear_cx_r + ear_w - 3.0
                        && progress > 0.2;
                    let col = if is_inner {
                        Color::Rgb(255, 160, 190)
                    } else {
                        Color::Rgb(200, 200, 210)
                    };
                    plot(canvas, w, h, draw_x, draw_y, col);
                }
            }

            // ==========================================
            // СЛОЙ 4: ГЛАЗА (Большие и круглые)
            // ==========================================
            let eye_y = head_cy - 5.0;
            let eye_r = 12.0;

            let dist_l = ((x as f64 + 22.0).powi(2) + ((y as f64 - eye_y) * 2.0).powi(2)).sqrt();
            if dist_l <= eye_r {
                let col = if dist_l > eye_r - 2.0 {
                    Color::Rgb(50, 50, 60)
                } else {
                    Color::Rgb(10, 10, 15)
                };
                plot(canvas, w, h, draw_x, draw_y, col);
                // Блики
                if x > -27 && x < -17 && (y as f64) > eye_y - 5.0 && (y as f64) < eye_y + 2.0 {
                    plot(canvas, w, h, draw_x, draw_y, Color::White);
                }
                if x > -15 && x < -12 && (y as f64) > eye_y + 4.0 && (y as f64) < eye_y + 7.0 {
                    plot(canvas, w, h, draw_x, draw_y, Color::White);
                }
            }

            let dist_r = ((x as f64 - 22.0).powi(2) + ((y as f64 - eye_y) * 2.0).powi(2)).sqrt();
            if dist_r <= eye_r {
                let col = if dist_r > eye_r - 2.0 {
                    Color::Rgb(50, 50, 60)
                } else {
                    Color::Rgb(10, 10, 15)
                };
                plot(canvas, w, h, draw_x, draw_y, col);
                // Блики
                if x > 17 && x < 27 && (y as f64) > eye_y - 5.0 && (y as f64) < eye_y + 2.0 {
                    plot(canvas, w, h, draw_x, draw_y, Color::White);
                }
                if x > 12 && x < 15 && (y as f64) > eye_y + 4.0 && (y as f64) < eye_y + 7.0 {
                    plot(canvas, w, h, draw_x, draw_y, Color::White);
                }
            }

            // ==========================================
            // СЛОЙ 5: НОС
            // ==========================================
            let nose_y = (head_cy + 10.0) as i32;
            if y >= nose_y && y <= nose_y + 5 && x >= -5 && x <= 5 {
                let width = 5 - (y - nose_y);
                if (x as i32).abs() <= width {
                    let col = if y == nose_y || x == -width || x == width {
                        Color::Rgb(200, 70, 90)
                    } else {
                        Color::Rgb(255, 120, 150)
                    };
                    plot(canvas, w, h, draw_x, draw_y, col);
                }
            }

            // ==========================================
            // СЛОЙ 6: ЛАПА
            // ==========================================
            let paw_scale = 1.0 + bass * 0.8; // Плавное увеличение
            let paw_rx = 25.0 * paw_scale;
            let paw_ry = 16.0 * paw_scale;
            let paw_cy = 45.0 - (bass * 10.0);

            let dist_paw = (x as f64).powi(2) / (paw_rx * paw_rx)
                + ((y as f64 - paw_cy).powi(2)) / (paw_ry * paw_ry);

            if dist_paw <= 1.0 {
                if dist_paw > 0.85 {
                    plot(canvas, w, h, draw_x, draw_y, Color::Rgb(70, 70, 80)); // Контур
                } else {
                    let col = if bass > 0.5 {
                        Color::Rgb(255, 255, 255)
                    } else {
                        Color::Rgb(230, 230, 240)
                    };
                    plot(canvas, w, h, draw_x, draw_y, col);
                }
            }

            let pad_color = if treble > 0.5 {
                Color::Rgb(255, 50, 120)
            } else {
                Color::Rgb(120, 50, 70)
            };

            // Подушечки
            if ((x as f64).powi(2) / 2.5 + (y as f64 - (paw_cy + 3.0)).powi(2)) <= 30.0 {
                plot(canvas, w, h, draw_x, draw_y, pad_color);
            }
            for i in 0..4 {
                let px = -12.0 + i as f64 * 8.0;
                let py = paw_cy - 6.0 - (i as f64 - 1.5).powi(2) * 1.0;
                if ((x as f64 - px).powi(2) + (y as f64 - py).powi(2)) <= 9.0 {
                    plot(canvas, w, h, draw_x, draw_y, pad_color);
                }
            }
        }
    }
}

pub fn draw_reactore(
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

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let size = (w.min(h) as f64 * 0.43).max(2.0);

    let major_r = size * 0.58;
    let minor_r = size * 0.23 * (1.0 + bass * 0.22);

    let rotation_x = t * 0.38;
    let rotation_y = t * 0.55;
    let rotation_z = t * 0.18;

    let focal = 420.0;

    let project = |x: f64, y: f64, z: f64| -> (i32, i32, f64) {
        let (rx, ry, rz) =
            rotate_3d(x, y, z, rotation_x, rotation_y + rotation_z);

        let depth = (rz + size * 2.0) / (size * 4.0);
        let scale = focal / (focal + rz + size * 2.0);

        let px = cx + rx * scale;
        let py = cy + ry * scale;

        (px as i32, py as i32, depth.clamp(0.0, 1.0))
    };

    let hash = |n: f64| -> f64 {
        let v = (n * 127.1 + 311.7).sin() * 43758.5453;
        v - v.floor()
    };

    for i in 0..750 {
        let fi = i as f64;

        let sx = hash(fi * 1.37 + 10.0);
        let sy = hash(fi * 2.71 + 50.0);

        let x = (sx * w as f64) as i32;
        let y = (sy * h as f64) as i32;

        let twinkle = (t * (0.7 + hash(fi) * 2.0)
            + fi * 3.1).sin();

        let brightness = (twinkle * 0.5 + 0.5)
            * (0.5 + hash(fi + 100.0) * 0.5);

        let color = if brightness > 0.88 {
            Color::Rgb(210, 220, 255)
        } else if brightness > 0.65 {
            Color::Rgb(110, 145, 210)
        } else {
            Color::Rgb(38, 52, 91)
        };

        plot(canvas, w, h, x, y, color);

        // Bright star cross
        if brightness > 0.94 {
            plot(canvas, w, h, x - 1, y, Color::Rgb(75, 105, 175));
            plot(canvas, w, h, x + 1, y, Color::Rgb(75, 105, 175));
            plot(canvas, w, h, x, y - 1, Color::Rgb(75, 105, 175));
            plot(canvas, w, h, x, y + 1, Color::Rgb(75, 105, 175));
        }
    }

    for layer in 0..7 {
        let lf = layer as f64;

        let base_angle = lf * 0.9 + t * 0.025;
        let cloud_radius = size * (0.65 + lf * 0.17);

        for i in 0..260 {
            let fi = i as f64;

            let angle = fi * 0.19 + base_angle;
            let noise = hash(fi + lf * 500.0);

            let radius = cloud_radius
                * (0.65 + noise * 0.65);

            let spiral = angle + radius * 0.008;

            let spread = size * (0.22 + noise * 0.18);

            let x = cx
                + spiral.cos() * radius
                + (fi * 0.7).sin() * spread;

            let y = cy
                + spiral.sin() * radius * 0.58
                + (fi * 0.4).cos() * spread * 0.7;

            let intensity = (noise * 0.65
                + (angle * 3.0 + t * 0.2).sin().abs() * 0.35)
                .clamp(0.0, 1.0);

            let color = if lf < 2.0 {
                Color::Rgb(
                    (12.0 + intensity * 28.0) as u8,
                    (10.0 + intensity * 20.0) as u8,
                    (35.0 + intensity * 65.0) as u8,
                )
            } else if lf < 5.0 {
                Color::Rgb(
                    (20.0 + intensity * 42.0) as u8,
                    (8.0 + intensity * 15.0) as u8,
                    (40.0 + intensity * 75.0) as u8,
                )
            } else {
                Color::Rgb(
                    (8.0 + intensity * 20.0) as u8,
                    (20.0 + intensity * 30.0) as u8,
                    (45.0 + intensity * 65.0) as u8,
                )
            };

            plot(canvas, w, h, x as i32, y as i32, color);
        }
    }

    for arm in 0..5 {
        let af = arm as f64;
        let mut previous: Option<(i32, i32)> = None;

        for i in 0..180 {
            let fi = i as f64 / 180.0;

            let angle = fi * 5.5 + af * 1.256 + t * 0.035;
            let radius = size * (0.55 + fi * 1.1);

            let wave = (fi * 18.0 + t * 0.4 + af).sin();

            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius * 0.56
                + wave * size * 0.055;

            let px = x as i32;
            let py = y as i32;

            if let Some((old_x, old_y)) = previous {
                if i % 2 == 0 {
                    let color = if arm % 2 == 0 {
                        Color::Rgb(32, 45, 105)
                    } else {
                        Color::Rgb(65, 24, 95)
                    };

                    draw_line(
                        canvas, w, h,
                        old_x, old_y,
                        px, py,
                        color,
                    );
                }
            }

            previous = Some((px, py));
        }
    }

    for ring in 0..4 {
        let rf = ring as f64;

        let radius = size * (1.15 + rf * 0.24);
        let mut previous: Option<(i32, i32)> = None;

        for i in 0..=180 {
            let angle = i as f64 / 180.0
                * std::f64::consts::TAU;

            let wobble = (angle * 3.0 + t * 0.1).sin()
                * size * 0.012;

            let r = radius + wobble;

            let x = cx + angle.cos() * r;
            let y = cy + angle.sin() * r * 0.58;

            let px = x as i32;
            let py = y as i32;

            if let Some((old_x, old_y)) = previous {
                let color = if ring % 2 == 0 {
                    Color::Rgb(25, 37, 75)
                } else {
                    Color::Rgb(43, 25, 75)
                };

                draw_line(
                    canvas, w, h,
                    old_x, old_y,
                    px, py,
                    color,
                );
            }

            previous = Some((px, py));
        }
    }

    for i in 0..180 {
        let fi = i as f64;

        let angle = hash(fi * 1.91) * std::f64::consts::TAU;
        let radius = size * (0.8 + hash(fi * 3.7) * 1.25);

        let drift = t * (0.025 + hash(fi) * 0.045);

        let x = cx + (angle + drift).cos() * radius;
        let y = cy + (angle + drift).sin() * radius * 0.65;

        let color = if i % 9 == 0 {
            Color::Rgb(100, 75, 160)
        } else if i % 4 == 0 {
            Color::Rgb(55, 65, 125)
        } else {
            Color::Rgb(28, 38, 75)
        };

        plot(canvas, w, h, x as i32, y as i32, color);
    }

    for i in 0..18 {
        let fi = i as f64;

        let angle = hash(fi * 9.3) * std::f64::consts::TAU;
        let radius = size * (1.2 + hash(fi * 4.1) * 1.1);

        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius * 0.65;

        let pulse = (t * 1.5 + fi).sin().abs();

        let color = if pulse > 0.75 {
            Color::Rgb(180, 190, 255)
        } else {
            Color::Rgb(80, 105, 175)
        };

        let px = x as i32;
        let py = y as i32;

        plot(canvas, w, h, px, py, color);

        if pulse > 0.8 {
            draw_line(
                canvas, w, h,
                px - 2, py,
                px + 2, py,
                Color::Rgb(55, 75, 130),
            );

            draw_line(
                canvas, w, h,
                px, py - 2,
                px, py + 2,
                Color::Rgb(55, 75, 130),
            );
        }
    }

    let major_steps = 48;
    let minor_steps = 16;

    for i in 0..major_steps {
        let u1 = i as f64 / major_steps as f64 * std::f64::consts::TAU;
        let u2 = (i + 1) as f64 / major_steps as f64
            * std::f64::consts::TAU;

        let mut prev = None;

        for j in 0..=minor_steps {
            let v = j as f64 / minor_steps as f64
                * std::f64::consts::TAU;

            let pulse = (u1 * 5.0 + t * 2.5).sin() * bass * 0.12;
            let distortion = (v * 4.0 + t * 2.0).cos() * mid * 0.07;

            let r = minor_r * (1.0 + pulse + distortion);

            let ring = major_r + r * v.cos();

            let x = ring * u1.cos();
            let y = r * v.sin();
            let z = ring * u1.sin();

            let (px, py, depth) = project(x, y, z);

            if let Some((old_x, old_y)) = prev {
                let color = if treble > 0.75 && j % 4 == 0 {
                    Color::White
                } else {
                    get_gradient(1.0 - depth)
                };

                draw_line(
                    canvas, w, h,
                    old_x, old_y,
                    px, py,
                    color,
                );
            }

            prev = Some((px, py));
        }

        let mut prev = None;

        for j in 0..=minor_steps {
            let v = j as f64 / minor_steps as f64
                * std::f64::consts::TAU;

            let pulse = (u2 * 5.0 + t * 2.5).sin() * bass * 0.12;
            let distortion = (v * 4.0 + t * 2.0).cos() * mid * 0.07;

            let r = minor_r * (1.0 + pulse + distortion);
            let ring = major_r + r * v.cos();

            let x = ring * u2.cos();
            let y = r * v.sin();
            let z = ring * u2.sin();

            let (px, py, depth) = project(x, y, z);

            if let Some((old_x, old_y)) = prev {
                let color = get_gradient(0.15 + depth * 0.8);

                draw_line(
                    canvas, w, h,
                    old_x, old_y,
                    px, py,
                    color,
                );
            }

            prev = Some((px, py));
        }
    }

    let core_r = size * 0.20 * (1.0 + bass * 0.35);

    for ring in 0..5 {
        let radius = core_r * (0.25 + ring as f64 * 0.18);
        let steps = 48;

        let mut prev = None;

        for i in 0..=steps {
            let angle = i as f64 / steps as f64
                * std::f64::consts::TAU;

            let wave = (angle * 6.0 + t * 3.0).sin() * mid * 0.12;

            let r = radius * (1.0 + wave);

            let x = r * angle.cos();
            let y = r * angle.sin();

            let (rx, ry, _) = rotate_3d(
                x,
                y,
                0.0,
                rotation_x,
                rotation_y,
            );

            let px = (cx + rx) as i32;
            let py = (cy + ry) as i32;

            if let Some((old_x, old_y)) = prev {
                let color = if ring == 0 || treble > 0.8 {
                    Color::White
                } else {
                    get_gradient(ring as f64 / 5.0)
                };

                draw_line(
                    canvas, w, h,
                    old_x, old_y,
                    px, py,
                    color,
                );
            }

            prev = Some((px, py));
        }
    }

    for orbit in 0..3 {
        let radius = size * (0.88 + orbit as f64 * 0.15);

        let tilt: f64 = match orbit {
            0 => 0.35,
            1 => 1.15,
            _ => 1.8,
        };

        let mut prev = None;

        for i in 0..=120 {
            let angle = i as f64 / 120.0
                * std::f64::consts::TAU;

            let wobble =
                (angle * 8.0 + t * 2.0).sin() * bass * 0.035;

            let r = radius * (1.0 + wobble);

            let x = r * angle.cos();
            let y = r * angle.sin() * tilt.cos();
            let z = r * angle.sin() * tilt.sin();

            let (px, py, depth) = project(x, y, z);

            if let Some((old_x, old_y)) = prev {
                let color = if i % 20 == 0 && treble > 0.35 {
                    Color::White
                } else {
                    get_gradient(0.25 + depth * 0.65)
                };

                draw_line(
                    canvas, w, h,
                    old_x, old_y,
                    px, py,
                    color,
                );
            }

            prev = Some((px, py));
        }
    }

    for i in 0..64 {
        let angle = i as f64 / 64.0
            * std::f64::consts::TAU
            + t * 0.35;

        let wave = (angle * 8.0 + t * 4.0).sin();

        let inner = size * 0.75;
        let outer = size * (
            0.95 + wave.abs() * 0.16 + treble * 0.12
        );

        let x1 = cx + angle.cos() * inner;
        let y1 = cy + angle.sin() * inner;

        let x2 = cx + angle.cos() * outer;
        let y2 = cy + angle.sin() * outer;

        let color = if i % 4 == 0 && treble > 0.3 {
            Color::White
        } else {
            get_gradient((wave + 1.0) * 0.5)
        };

        draw_line(
            canvas, w, h,
            x1 as i32, y1 as i32,
            x2 as i32, y2 as i32,
            color,
        );
    }

    for i in 0..36 {
        let fi = i as f64;

        let angle = fi * 2.399 + t * (0.5 + treble);
        let radius = size * (
            0.55 + (fi * 1.7 + t * 2.0).sin().abs() * 0.55
        );

        let x = angle.cos() * radius;
        let y = angle.sin() * radius;
        let z = (fi * 0.7 + t * 3.0).sin() * size * 0.35;

        let (px, py, _) = project(x, y, z);

        let color = if treble > 0.2 {
            Color::White
        } else {
            get_gradient(0.7)
        };

        plot(canvas, w, h, px, py, color);
    }
}

pub fn draw_summer_memories(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    if w < 20 || h < 12 || canvas.len() < w * h {
        return;
    }

    let wf = w as f64;
    let hf = h as f64;

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let bass_pulse = bass * 0.7 + (t * 1.3).sin().abs() * bass * 0.3;
    let wind = (t * 0.35).sin() * 0.7 + mid * 1.3;
    let rain_energy = 0.25 + treble * 0.75;

    let put = |c: &mut [(u8, Color)], x: f64, y: f64, color: Color| {
        plot_f64(c, w, h, x, y, color);
    };

    let line = |c: &mut [(u8, Color)],
                x1: f64, y1: f64, x2: f64, y2: f64, color: Color| {
        draw_line_f64(c, w, h, x1, y1, x2, y2, color);
    };

    let rgb = |r: u8, g: u8, b: u8| Color::Rgb(r, g, b);

    let smooth = |a: f64, b: f64, x: f64| {
        let v = ((x - a) / (b - a)).clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };

    let hash = |x: f64, y: f64| -> f64 {
        let n = (x * 127.1 + y * 311.7).sin() * 43758.5453;
        n.fract().abs()
    };

    let noise = |x: f64, y: f64| -> f64 {
        let ix = x.floor();
        let iy = y.floor();
        let fx = x - ix;
        let fy = y - iy;

        let ux = fx * fx * (3.0 - 2.0 * fx);
        let uy = fy * fy * (3.0 - 2.0 * fy);

        let a = hash(ix, iy);
        let b = hash(ix + 1.0, iy);
        let c = hash(ix, iy + 1.0);
        let d = hash(ix + 1.0, iy + 1.0);

        let top = a + (b - a) * ux;
        let bottom = c + (d - c) * ux;

        top + (bottom - top) * uy
    };

    // ============================================================
    // 1. НЕБО — ТЁПЛЫЕ ЛЕТНИЕ СУМЕРКИ
    // ============================================================

    for y in 0..h {
        let fy = y as f64 / hf;
        let horizon = smooth(0.08, 0.78, fy);

        for x in 0..w {
            let fx = x as f64 / wf;

            let cloud = noise(
                fx * 7.0 + t * 0.012 + mid * 0.1,
                fy * 5.0,
            );

            let cloud_mask = smooth(0.58, 0.83, cloud)
                * (1.0 - smooth(0.45, 0.85, fy));

            let mut r = 43.0 + horizon * 177.0;
            let mut g = 43.0 + horizon * 105.0;
            let mut b = 65.0 + horizon * 29.0;

            r += cloud_mask * 29.0;
            g += cloud_mask * 18.0;
            b += cloud_mask * 11.0;

            let haze = smooth(0.55, 0.95, fy);

            r += haze * 12.0;
            g += haze * 8.0;

            put(
                canvas,
                fx * wf,
                fy * hf,
                rgb(
                    r.clamp(0.0, 255.0) as u8,
                    g.clamp(0.0, 255.0) as u8,
                    b.clamp(0.0, 255.0) as u8,
                ),
            );
        }
    }

    // ============================================================
    // 2. СОЛНЦЕ И СВЕЧЕНИЕ
    // ============================================================

    let sun_x = wf * 0.76;
    let sun_y = hf * 0.37;
    let sun_r = (hf * 0.105).max(2.0);

    for y in 0..h {
        for x in 0..w {
            let dx = x as f64 - sun_x;
            let dy = y as f64 - sun_y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < sun_r * 3.0 {
                let glow = (1.0 - dist / (sun_r * 3.0)).powi(2);

                put(
                    canvas,
                    x as f64,
                    y as f64,
                    rgb(
                        (93.0 + glow * 110.0) as u8,
                        (65.0 + glow * 80.0) as u8,
                        (61.0 + glow * 43.0) as u8,
                    ),
                );
            }
        }
    }

    for y in 0..h {
        for x in 0..w {
            let dx = x as f64 - sun_x;
            let dy = y as f64 - sun_y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < sun_r {
                let stripe = ((y as f64 * 0.7).sin() * 5.0).max(0.0);

                put(
                    canvas,
                    x as f64,
                    y as f64,
                    rgb(255, 191, 116, ),
                );

                if stripe > 2.0 {
                    put(
                        canvas,
                        x as f64,
                        y as f64,
                        rgb(255, 208, 143),
                    );
                }
            }
        }
    }

    // ============================================================
    // 3. ДАЛЬНИЕ ХОЛМЫ
    // ============================================================

    let hill1 = |x: f64| {
        hf * 0.61
            + (x * 0.012 + 1.0).sin() * hf * 0.045
            + (x * 0.027).sin() * hf * 0.018
    };

    for x in 0..w {
        let top = hill1(x as f64).max(0.0) as usize;

        for y in top..h {
            put(canvas, x as f64, y as f64, rgb(67, 59, 55));
        }
    }

    let hill2 = |x: f64| {
        hf * 0.72
            + (x * 0.009 + 2.0).sin() * hf * 0.035
            + (x * 0.021 + 1.0).sin() * hf * 0.015
    };

    for x in 0..w {
        let top = hill2(x as f64).max(0.0) as usize;

        for y in top..h {
            put(canvas, x as f64, y as f64, rgb(83, 69, 55));
        }
    }

    // ============================================================
    // 4. ЗЕМЛЯ И ТРАВА
    // ============================================================

    for y in 0..h {
        if y as f64 / hf > 0.78 {
            for x in 0..w {
                let n = noise(x as f64 * 0.12, y as f64 * 0.08);
                let shade = n * 15.0;

                put(
                    canvas,
                    x as f64,
                    y as f64,
                    rgb(
                        (37.0 + shade) as u8,
                        (47.0 + shade) as u8,
                        (34.0 + shade * 0.5) as u8,
                    ),
                );
            }
        }
    }

    // ============================================================
    // 5. ДОМ — ОСНОВНАЯ АРХИТЕКТУРА
    // ============================================================

    let house_x = wf * 0.20;
    let house_y = hf * 0.56;
    let house_w = wf * 0.31;
    let house_h = hf * 0.25;

    let wall = rgb(133, 88, 61);
    let wall_light = rgb(160, 111, 77);
    let wall_dark = rgb(88, 58, 45);
    let wood = rgb(78, 51, 39);
    let wood_light = rgb(145, 96, 61);
    let wood_shadow = rgb(48, 39, 34);

    // Тень под домом.
    line(
        canvas,
        house_x - 3.0,
        house_y + house_h + 2.0,
        house_x + house_w + 3.0,
        house_y + house_h + 2.0,
        rgb(34, 39, 31),
    );

    // Стены.
    for y in 0..house_h as usize {
        for x in 0..house_w as usize {
            let shade = x as f64 / house_w;
            let vertical = y as f64 / house_h;

            let color = if shade < 0.18 {
                wall_dark
            } else if vertical < 0.12 {
                wall_light
            } else {
                wall
            };

            put(
                canvas,
                house_x + x as f64,
                house_y + y as f64,
                color,
            );
        }
    }

    // Тонкие доски на фасаде.
    for i in 1..12 {
        let x = house_x + house_w * i as f64 / 12.0;

        line(
            canvas,
            x,
            house_y + 2.0,
            x,
            house_y + house_h - 1.0,
            rgb(112, 72, 51),
        );
    }

    // Нижняя деревянная обвязка.
    line(
        canvas,
        house_x,
        house_y + house_h - 1.0,
        house_x + house_w,
        house_y + house_h - 1.0,
        wood,
    );

    // Угловые доски.
    for x in [house_x + 1.0, house_x + house_w - 2.0] {
        line(
            canvas,
            x,
            house_y,
            x,
            house_y + house_h,
            wood_light,
        );
    }

    // ============================================================
    // 6. КРЫША — СТАРАЯ ТЁМНАЯ ЧЕРЕПИЦА
    // ============================================================

    let roof_left = house_x - house_w * 0.13;
    let roof_right = house_x + house_w * 1.13;
    let roof_peak_x = house_x + house_w * 0.49;
    let roof_peak_y = house_y - house_h * 0.57;

    let roof_color = rgb(48, 39, 39);
    let roof_highlight = rgb(105, 65, 49);

    // Заполнение крыши.
    for x in 0..(roof_right - roof_left).max(1.0) as usize {
        let px = roof_left + x as f64;

        let ratio = ((px - roof_left) / (roof_peak_x - roof_left)).clamp(0.0, 1.0);

        let left_y = house_y - (house_y - roof_peak_y) * ratio;

        let ratio_right = ((px - roof_peak_x) / (roof_right - roof_peak_x)).clamp(0.0, 1.0);

        let right_y = roof_peak_y + (house_y - roof_peak_y) * ratio_right;

        let top_y = if px < roof_peak_x {
            left_y
        } else {
            right_y
        };

        for y in top_y.max(0.0) as usize..house_y as usize {
            put(canvas, px, y as f64, roof_color);
        }
    }

    // Контур крыши.
    line(canvas, roof_left, house_y, roof_peak_x, roof_peak_y, roof_highlight);
    line(canvas, roof_peak_x, roof_peak_y, roof_right, house_y, roof_highlight);

    // Нижний край крыши.
    line(
        canvas,
        roof_left - 1.0,
        house_y,
        roof_right + 1.0,
        house_y,
        rgb(39, 33, 32),
    );

    // Ряды черепицы.
    for row in 1..5 {
        let p = row as f64 / 5.0;
        let y = roof_peak_y + p * (house_y - roof_peak_y);

        let half_width = (roof_right - roof_peak_x) * p;

        line(
            canvas,
            roof_peak_x - half_width,
            y,
            roof_peak_x + half_width,
            y,
            rgb(76, 53, 46),
        );
    }

    // Старая труба.
    let chimney_x = house_x + house_w * 0.72;
    let chimney_y = roof_peak_y + 1.0;

    for y in 0..(house_h * 0.32).max(2.0) as usize {
        for x in 0..(house_w * 0.075).max(2.0) as usize {
            put(
                canvas,
                chimney_x + x as f64,
                chimney_y + y as f64,
                rgb(94, 54, 45),
            );
        }
    }

    line(
        canvas,
        chimney_x - 1.0,
        chimney_y,
        chimney_x + house_w * 0.075 + 1.0,
        chimney_y,
        rgb(130, 79, 59),
    );

    // Кирпичная текстура трубы.
    for i in 0..4 {
        let yy = chimney_y + i as f64 * 2.0;

        line(
            canvas,
            chimney_x,
            yy,
            chimney_x + house_w * 0.075,
            yy,
            rgb(115, 68, 54),
        );
    }

    // Дым.
    for i in 0..45 {
        let p = i as f64 / 45.0;

        let sx = chimney_x + 1.0
            + (t * 0.35 + p * 5.0).sin() * (1.0 + p * 2.5);

        let sy = chimney_y - p * hf * 0.20;

        let alpha = 1.0 - p;

        put(
            canvas,
            sx,
            sy,
            rgb(
                (110.0 + alpha * 30.0) as u8,
                (105.0 + alpha * 26.0) as u8,
                (105.0 + alpha * 25.0) as u8,
            ),
        );
    }

    // ============================================================
    // 7. ДВЕРЬ — СТАРАЯ ДЕРЕВЯННАЯ
    // ============================================================

    let door_x = house_x + house_w * 0.43;
    let door_y = house_y + house_h * 0.35;
    let door_w = house_w * 0.19;
    let door_h = house_h * 0.65;

    for y in 0..door_h as usize {
        for x in 0..door_w as usize {
            let shade = x as f64 / door_w;

            let color = if shade < 0.5 {
                rgb(66, 44, 36)
            } else {
                rgb(83, 52, 39)
            };

            put(canvas, door_x + x as f64, door_y + y as f64, color);
        }
    }

    // Рама двери.
    line(canvas, door_x - 1.0, door_y, door_x + door_w, door_y, wood_light);
    line(canvas, door_x - 1.0, door_y, door_x - 1.0, door_y + door_h, wood_light);
    line(canvas, door_x + door_w, door_y, door_x + door_w, door_y + door_h, wood);

    // Доски двери.
    for i in 1..4 {
        let x = door_x + door_w * i as f64 / 4.0;

        line(
            canvas,
            x,
            door_y + 2.0,
            x,
            door_y + door_h - 1.0,
            rgb(105, 67, 48),
        );
    }

    // Верхняя декоративная панель.
    line(
        canvas,
        door_x + 1.0,
        door_y + door_h * 0.28,
        door_x + door_w - 1.0,
        door_y + door_h * 0.28,
        wood_light,
    );

    // Ручка.
    put(
        canvas,
        door_x + door_w * 0.82,
        door_y + door_h * 0.53,
        rgb(206, 157, 79),
    );

    // ============================================================
    // 8. ОКНА — ТЁПЛЫЙ СВЕТ И ЗАНАВЕСКИ
    // ============================================================

    let window_y = house_y + house_h * 0.31;

    let window_positions = [
        house_x + house_w * 0.13,
        house_x + house_w * 0.69,
    ];

    let window_w = house_w * 0.17;
    let window_h = house_h * 0.29;

    let window_breath = (t * 0.8).sin() * 0.5 + 0.5;
    let window_glow = bass_pulse * 20.0 + window_breath * 8.0;

    for (index, &wx) in window_positions.iter().enumerate() {
        // Тёмный проём.
        for y in 0..window_h as usize {
            for x in 0..window_w as usize {
                put(
                    canvas,
                    wx + x as f64,
                    window_y + y as f64,
                    rgb(53, 43, 37),
                );
            }
        }

        // Золотое свечение внутри.
        for y in 1..(window_h - 1.0).max(1.0) as usize {
            for x in 1..(window_w - 1.0).max(1.0) as usize {
                let brightness = if (x + y + index) % 5 == 0 { 0.82 } else { 1.0 };

                put(
                    canvas,
                    wx + x as f64,
                    window_y + y as f64,
                    rgb(
                        255,
                        (155.0 + window_glow * brightness) as u8,
                        72,
                    ),
                );
            }
        }

        // Рамы.
        line(canvas, wx - 1.0, window_y - 1.0, wx + window_w, window_y - 1.0, wood_light);
        line(canvas, wx - 1.0, window_y + window_h, wx + window_w, window_y + window_h, wood_light);
        line(canvas, wx - 1.0, window_y - 1.0, wx - 1.0, window_y + window_h, wood_light);
        line(canvas, wx + window_w, window_y - 1.0, wx + window_w, window_y + window_h, wood_light);

        // Перекладины.
        line(
            canvas,
            wx + window_w * 0.5,
            window_y,
            wx + window_w * 0.5,
            window_y + window_h,
            wood,
        );

        line(
            canvas,
            wx,
            window_y + window_h * 0.5,
            wx + window_w,
            window_y + window_h * 0.5,
            wood,
        );

        // Занавески.
        let curtain = rgb(218, 169, 124);

        line(
            canvas,
            wx + 1.0,
            window_y + 1.0,
            wx + window_w * 0.27,
            window_y + window_h * 0.85,
            curtain,
        );

        line(
            canvas,
            wx + window_w - 1.0,
            window_y + 1.0,
            wx + window_w * 0.73,
            window_y + window_h * 0.85,
            curtain,
        );

        // Подоконник.
        line(
            canvas,
            wx - 2.0,
            window_y + window_h + 1.0,
            wx + window_w + 2.0,
            window_y + window_h + 1.0,
            wood_light,
        );

        // Цветочный горшок на подоконнике.
        let pot_x = wx + window_w * 0.5;
        let pot_y = window_y + window_h + 2.0;

        put(canvas, pot_x, pot_y, rgb(150, 81, 53));
        put(canvas, pot_x - 1.0, pot_y, rgb(150, 81, 53));

        put(canvas, pot_x, pot_y - 1.0, rgb(74, 111, 60));
        put(canvas, pot_x + 1.0, pot_y - 2.0, rgb(190, 111, 88));
    }

    // ============================================================
    // 9. НАЛИЧНИКИ И РЕЗНОЙ ДЕКОР ФАСАДА
    // ============================================================

    let trim = rgb(188, 139, 95);

    // Верхний декоративный карниз.
    line(
        canvas,
        house_x - 1.0,
        house_y + 1.0,
        house_x + house_w + 1.0,
        house_y + 1.0,
        trim,
    );

    // Узор под крышей.
    for i in 0..17 {
        let x = house_x + house_w * i as f64 / 17.0;

        put(
            canvas,
            x,
            house_y + 3.0,
            trim,
        );

        if i % 2 == 0 {
            put(
                canvas,
                x,
                house_y + 4.0,
                rgb(105, 72, 52),
            );
        }
    }

    // Декоративные угловые элементы.
    for x in [house_x + 3.0, house_x + house_w - 3.0] {
        for i in 0..4 {
            put(
                canvas,
                x,
                house_y + 6.0 + i as f64 * 2.0,
                trim,
            );
        }
    }

    // ============================================================
    // 10. КРЫЛЬЦО И КОЗЫРЁК
    // ============================================================

    let porch_x = house_x + house_w * 0.29;
    let porch_y = house_y + house_h * 0.82;
    let porch_w = house_w * 0.57;

    // Тёмная тень под крышей крыльца.
    line(
        canvas,
        porch_x - 3.0,
        house_y + house_h * 0.28,
        porch_x + porch_w + 3.0,
        house_y + house_h * 0.28,
        wood_shadow,
    );

    // Козырёк.
    line(
        canvas,
        porch_x - 3.0,
        house_y + house_h * 0.25,
        porch_x + porch_w + 3.0,
        house_y + house_h * 0.25,
        wood_light,
    );

    // Столбы.
    for px in [porch_x, porch_x + porch_w] {
        line(
            canvas,
            px,
            house_y + house_h * 0.27,
            px,
            porch_y,
            wood,
        );

        line(
            canvas,
            px + 1.0,
            house_y + house_h * 0.27,
            px + 1.0,
            porch_y,
            wood_light,
        );

        // Основания столбов.
        line(
            canvas,
            px - 1.0,
            porch_y,
            px + 2.0,
            porch_y,
            wood_light,
        );
    }

    // Перила.
    let rail_y = house_y + house_h * 0.55;

    line(
        canvas,
        porch_x + 2.0,
        rail_y,
        porch_x + porch_w - 2.0,
        rail_y,
        wood_light,
    );

    for i in 0..6 {
        let x = porch_x + 4.0 + i as f64 * (porch_w - 8.0) / 5.0;

        line(
            canvas,
            x,
            rail_y,
            x,
            porch_y,
            wood,
        );
    }

    // Пол крыльца.
    line(
        canvas,
        porch_x - 2.0,
        porch_y,
        porch_x + porch_w + 2.0,
        porch_y,
        wood_light,
    );

    line(
        canvas,
        porch_x,
        porch_y + 2.0,
        porch_x + porch_w,
        porch_y + 2.0,
        wood_shadow,
    );

    // Доски пола.
    for i in 0..7 {
        let x = porch_x + i as f64 * porch_w / 7.0;

        line(
            canvas,
            x,
            porch_y,
            x,
            porch_y + 2.0,
            wood,
        );
    }

    // Ступеньки.
    for i in 0..3 {
        let p = i as f64;

        let sx = porch_x + porch_w * 0.27 - p * 1.5;
        let sy = porch_y + 3.0 + p * 2.0;
        let sw = porch_w * 0.46 + p * 3.0;

        line(canvas, sx, sy, sx + sw, sy, wood_light);
        line(canvas, sx, sy + 1.0, sx + sw, sy + 1.0, wood_shadow);
    }

    // ============================================================
    // 11. ФОНАРЬ НА КРЫЛЬЦЕ
    // ============================================================

    let lamp_x = house_x + house_w * 0.64;
    let lamp_y = house_y + house_h * 0.40;

    line(canvas, lamp_x - 2.0, lamp_y - 3.0, lamp_x + 2.0, lamp_y - 3.0, wood);
    line(canvas, lamp_x, lamp_y - 3.0, lamp_x, lamp_y - 1.0, wood);

    // Корпус.
    line(canvas, lamp_x - 1.0, lamp_y - 1.0, lamp_x + 1.0, lamp_y - 1.0, wood_light);
    line(canvas, lamp_x - 1.0, lamp_y + 2.0, lamp_x + 1.0, lamp_y + 2.0, wood_light);
    line(canvas, lamp_x - 1.0, lamp_y - 1.0, lamp_x - 1.0, lamp_y + 2.0, wood);
    line(canvas, lamp_x + 1.0, lamp_y - 1.0, lamp_x + 1.0, lamp_y + 2.0, wood);

    let lamp_pulse = (t * 1.4).sin() * 0.5 + 0.5;

    put(
        canvas,
        lamp_x,
        lamp_y,
        rgb(
            255,
            (160.0 + lamp_pulse * 40.0 + bass * 15.0).min(255.0) as u8,
            75,
        ),
    );

    // Свет на стене.
    for i in 0..12 {
        let angle = i as f64 * std::f64::consts::TAU / 12.0;
        let radius = 2.0 + lamp_pulse * 2.0;

        put(
            canvas,
            lamp_x + angle.cos() * radius,
            lamp_y + angle.sin() * radius,
            rgb(132, 91, 55),
        );
    }

    // ============================================================
    // 12. ЦВЕТЫ, ГЕРАНЬ И ГОРШКИ
    // ============================================================

    let flower_positions = [
        (house_x + house_w * 0.09, house_y + house_h * 0.98),
        (house_x + house_w * 0.89, house_y + house_h * 0.98),
        (porch_x + 3.0, porch_y - 1.0),
        (porch_x + porch_w - 3.0, porch_y - 1.0),
    ];

    for (i, &(fx, fy)) in flower_positions.iter().enumerate() {
        let seed = i as f64 * 19.3;
        let sway = (t * 0.65 + seed).sin() * (0.5 + mid * 1.3);
        let stem = 3.0 + hash(seed, 1.0) * 3.0;

        line(
            canvas,
            fx,
            fy,
            fx + sway,
            fy - stem,
            rgb(72, 105, 57),
        );

        put(canvas, fx - 1.0, fy - stem * 0.4, rgb(77, 115, 61));
        put(canvas, fx + sway + 1.0, fy - stem * 0.7, rgb(77, 115, 61));

        let cx = fx + sway;
        let cy = fy - stem;

        let petals = if i % 2 == 0 {
            rgb(204, 102, 106)
        } else {
            rgb(221, 151, 132)
        };

        put(canvas, cx, cy, rgb(246, 190, 111));
        put(canvas, cx - 1.0, cy, petals);
        put(canvas, cx + 1.0, cy, petals);
        put(canvas, cx, cy - 1.0, petals);
        put(canvas, cx, cy + 1.0, petals);
    }

    // Горшки.
    for &(px, py) in &[
        (porch_x + 3.0, porch_y),
        (porch_x + porch_w - 3.0, porch_y),
    ] {
        line(canvas, px - 1.0, py + 1.0, px + 1.0, py + 1.0, rgb(151, 82, 54));
        line(canvas, px - 1.0, py + 2.0, px + 1.0, py + 2.0, rgb(122, 65, 46));
    }

    // ============================================================
    // 13. СТАРАЯ СКАМЕЙКА
    // ============================================================

    let bench_x = wf * 0.58;
    let bench_y = hf * 0.83;
    let bench_w = wf * 0.085;

    line(canvas, bench_x, bench_y, bench_x + bench_w, bench_y, wood_light);
    line(canvas, bench_x, bench_y + 1.0, bench_x + bench_w, bench_y + 1.0, wood_shadow);

    // Спинка.
    line(canvas, bench_x + 1.0, bench_y - 5.0, bench_x + bench_w - 1.0, bench_y - 5.0, wood_light);
    line(canvas, bench_x + 1.0, bench_y - 4.0, bench_x + 1.0, bench_y, wood);
    line(canvas, bench_x + bench_w - 1.0, bench_y - 4.0, bench_x + bench_w - 1.0, bench_y, wood);

    // Доски спинки.
    line(canvas, bench_x + 2.0, bench_y - 3.0, bench_x + bench_w - 2.0, bench_y - 3.0, wood);

    // Ножки.
    for lx in [bench_x + 2.0, bench_x + bench_w - 2.0] {
        line(canvas, lx, bench_y + 1.0, lx, bench_y + 5.0, wood_shadow);
    }

    // ============================================================
    // 14. КОШКА ВО ДВОРЕ
    // ============================================================

    let cat_x = wf * 0.71;
    let cat_y = hf * 0.84;

    let cat = rgb(37, 33, 32);

    // Тело.
    line(canvas, cat_x - 3.0, cat_y, cat_x + 3.0, cat_y, cat);

    // Голова и ушки.
    put(canvas, cat_x + 4.0, cat_y - 1.0, cat);
    put(canvas, cat_x + 3.0, cat_y - 2.0, cat);
    put(canvas, cat_x + 5.0, cat_y - 2.0, cat);

    // Лапки.
    for lx in [cat_x - 2.0, cat_x + 2.0, cat_x + 4.0] {
        line(canvas, lx, cat_y, lx, cat_y + 2.0, cat);
    }

    // Хвост.
    let tail = (t * 1.1).sin() * 2.0;

    line(
        canvas,
        cat_x - 3.0,
        cat_y,
        cat_x - 5.0 + tail,
        cat_y - 3.0,
        cat,
    );

    // Глаза.
    if (t * 0.4).sin() > 0.75 {
        put(canvas, cat_x + 4.0, cat_y - 1.0, rgb(220, 173, 88));
    }

    // ============================================================
    // 15. ДЕРЕВЬЯ И КОЛЫШУЩАЯСЯ ЛИСТВА
    // ============================================================

    let draw_tree = |c: &mut [(u8, Color)], tx: f64, ty: f64, scale: f64| {
        let sway = (t * 0.4 + tx * 0.1).sin()
            * scale * 0.035
            * (0.4 + mid * 1.4);

        line(
            c,
            tx,
            ty,
            tx + sway,
            ty - scale * 0.7,
            rgb(61, 44, 34),
        );

        // Ветви.
        line(
            c,
            tx + sway * 0.4,
            ty - scale * 0.35,
            tx - scale * 0.25 + sway,
            ty - scale * 0.62,
            rgb(61, 44, 34),
        );

        line(
            c,
            tx + sway * 0.5,
            ty - scale * 0.5,
            tx + scale * 0.23 + sway,
            ty - scale * 0.75,
            rgb(61, 44, 34),
        );

        // Крона.
        for i in 0..75 {
            let angle = i as f64 * 2.399963;
            let radius = (i as f64 / 75.0).sqrt() * scale * 0.48;

            let x = tx + angle.cos() * radius + sway;
            let y = ty - scale * 0.68 + angle.sin() * radius * 0.75;

            let leaf = if i % 5 == 0 {
                rgb(91, 91, 57)
            } else if i % 3 == 0 {
                rgb(60, 76, 48)
            } else {
                rgb(43, 58, 41)
            };

            put(c, x, y, leaf);
        }
    };

    draw_tree(canvas, wf * 0.10, hf * 0.76, hf * 0.27);
    draw_tree(canvas, wf * 0.89, hf * 0.77, hf * 0.30);
    draw_tree(canvas, wf * 0.97, hf * 0.77, hf * 0.20);

    // ============================================================
    // 16. ЗАБОР И ВОРОТА
    // ============================================================

    let fence_y = hf * 0.83;

    let fence = rgb(99, 69, 48);

    line(canvas, 0.0, fence_y, wf * 0.17, fence_y, fence);
    line(canvas, wf * 0.53, fence_y, wf, fence_y, fence);

    line(canvas, 0.0, fence_y + 3.0, wf * 0.17, fence_y + 3.0, wood_shadow);
    line(canvas, wf * 0.53, fence_y + 3.0, wf, fence_y + 3.0, wood_shadow);

    for i in 0..(wf / 5.0) as usize {
        let x = i as f64 * 5.0;

        if x > wf * 0.17 && x < wf * 0.53 {
            continue;
        }

        let wobble = (t * 0.2 + i as f64).sin() * 0.2;

        line(
            canvas,
            x,
            fence_y - 4.0 + wobble,
            x,
            fence_y + 7.0,
            fence,
        );
    }

    // Ворота.
    let gate_x = wf * 0.18;
    let gate_w = wf * 0.34;

    line(canvas, gate_x, fence_y - 4.0, gate_x + gate_w, fence_y - 4.0, wood_light);
    line(canvas, gate_x, fence_y + 7.0, gate_x + gate_w, fence_y + 7.0, wood);

    for i in 0..7 {
        let x = gate_x + i as f64 * gate_w / 6.0;

        line(canvas, x, fence_y - 4.0, x, fence_y + 7.0, fence);
    }

    // ============================================================
    // 17. КОЛОДЕЦ ВО ДВОРЕ
    // ============================================================

    let well_x = wf * 0.84;
    let well_y = hf * 0.88;
    let well_w = wf * 0.055;

    // Основание.
    line(canvas, well_x - well_w * 0.5, well_y, well_x + well_w * 0.5, well_y, rgb(111, 94, 72));
    line(canvas, well_x - well_w * 0.5, well_y + 1.0, well_x + well_w * 0.5, well_y + 1.0, rgb(76, 69, 59));

    // Боковые стенки.
    line(canvas, well_x - well_w * 0.5, well_y, well_x - well_w * 0.5, well_y + 5.0, rgb(91, 82, 68));
    line(canvas, well_x + well_w * 0.5, well_y, well_x + well_w * 0.5, well_y + 5.0, rgb(91, 82, 68));

    // Крыша колодца.
    line(canvas, well_x - well_w * 0.7, well_y - 5.0, well_x, well_y - 9.0, wood);
    line(canvas, well_x, well_y - 9.0, well_x + well_w * 0.7, well_y - 5.0, wood);

    // Перекладина.
    line(canvas, well_x - well_w * 0.5, well_y - 5.0, well_x + well_w * 0.5, well_y - 5.0, wood_light);

    // Ведро.
    put(canvas, well_x, well_y - 1.0, rgb(128, 103, 76));
    put(canvas, well_x + 1.0, well_y - 1.0, rgb(128, 103, 76));

    // ============================================================
    // 18. КАМЕННАЯ ДОРОЖКА
    // ============================================================

    let path_top = house_y + house_h;
    let path_bottom = hf * 0.99;
    let path_center = door_x + door_w * 0.5;

    for i in 0..11 {
        let p = i as f64 / 11.0;

        let y = path_top + p * (path_bottom - path_top);
        let spread = 2.0 + p * wf * 0.075;

        let center = path_center + (p * 0.8).sin() * wf * 0.025;

        let offset = (i as f64 * 7.13).sin() * 1.5;

        put(canvas, center - spread + offset, y, rgb(105, 92, 77));
        put(canvas, center - spread + 1.0 + offset, y, rgb(125, 105, 83));

        put(canvas, center + spread - offset, y + 1.0, rgb(105, 92, 77));
        put(canvas, center + spread - 1.0 - offset, y + 1.0, rgb(125, 105, 83));
    }

    // ============================================================
    // 19. БЕЛЬЁ НА ВЕРЁВКЕ
    // ============================================================

    let rope_x1 = wf * 0.57;
    let rope_x2 = wf * 0.82;
    let rope_y = hf * 0.66;

    let rope_sway = (t * 0.45).sin() * (0.5 + mid * 1.2);

    line(
        canvas,
        rope_x1,
        rope_y,
        rope_x2,
        rope_y + rope_sway,
        rgb(145, 116, 82),
    );

    let clothes = [
        rgb(191, 169, 135),
        rgb(157, 174, 160),
        rgb(197, 153, 130),
        rgb(185, 178, 151),
    ];

    for i in 0..4 {
        let x = rope_x1 + 3.0 + i as f64 * (rope_x2 - rope_x1 - 6.0) / 3.0;
        let y = rope_y + rope_sway * ((x - rope_x1) / (rope_x2 - rope_x1));

        line(canvas, x, y, x, y + 2.0, rgb(90, 75, 57));

        let sway = (t * 0.65 + i as f64).sin() * (0.4 + mid * 1.0);

        line(
            canvas,
            x - 1.0,
            y + 2.0,
            x + 2.0 + sway,
            y + 8.0,
            clothes[i],
        );

        line(
            canvas,
            x + 2.0 + sway,
            y + 8.0,
            x + 4.0 + sway,
            y + 8.0,
            clothes[i],
        );
    }

    // ============================================================
    // 20. ЛЕТНИЙ ДОЖДЬ
    // ============================================================

    let rain_count = (wf * (0.8 + rain_energy * 0.7)) as usize;

    for i in 0..rain_count {
        let seed = i as f64 * 17.731;

        let speed = 0.55 + hash(seed, 1.0) * 0.65;
        let phase = (t * speed + hash(seed, 2.0) * 8.0).rem_euclid(1.0);

        let depth = hash(seed, 3.0);

        let y = phase * (hf + 12.0) - 5.0;
        let angle = 0.12 + wind * 0.07;

        let base_x = hash(seed, 4.0) * wf;
        let x = (base_x + y * angle).rem_euclid(wf);

        let brightness = 0.35 + depth * 0.35 + rain_energy * 0.15;

        let rain_color = if y < hf * 0.55 {
            rgb(
                (105.0 + brightness * 45.0) as u8,
                (111.0 + brightness * 35.0) as u8,
                (120.0 + brightness * 25.0) as u8,
            )
        } else {
            rgb(
                (126.0 + brightness * 65.0) as u8,
                (109.0 + brightness * 42.0) as u8,
                (85.0 + brightness * 25.0) as u8,
            )
        };

        line(
            canvas,
            x,
            y,
            x - angle,
            y + 2.0,
            rain_color,
        );

        if depth > 0.92 && treble > 0.25 {
            put(canvas, x, y, rgb(213, 174, 123));
        }
    }

    // ============================================================
    // 21. ЛУЖИ И ОТРАЖЕНИЯ
    // ============================================================

    let puddles = [
        (wf * 0.17, hf * 0.94, 5.0),
        (wf * 0.48, hf * 0.96, 7.0),
        (wf * 0.77, hf * 0.94, 4.0),
    ];

    for (i, &(px, py, max_radius)) in puddles.iter().enumerate() {
        for ring in 0..3 {
            let phase = (
                t * (0.35 + ring as f64 * 0.08)
                + i as f64 * 13.7
                + ring as f64 * 0.37
            ).rem_euclid(1.0);

            let radius = 1.0 + phase * (max_radius + bass_pulse * 1.8);
            let alpha = 1.0 - phase;

            let color = rgb(
                (110.0 + alpha * 55.0) as u8,
                (96.0 + alpha * 47.0) as u8,
                (76.0 + alpha * 35.0) as u8,
            );

            for point in 0..32 {
                let angle = point as f64 / 32.0 * std::f64::consts::TAU;

                let wobble = (angle * 3.0 + t * 0.7).sin() * 0.5;

                put(
                    canvas,
                    px + angle.cos() * (radius + wobble),
                    py + angle.sin() * radius * 0.24,
                    color,
                );
            }
        }
    }

    // ============================================================
    // 22. СВЕТЛЯЧКИ
    // ============================================================

    let firefly_count = 18 + (treble * 22.0) as usize;

    for i in 0..firefly_count {
        let seed = i as f64 * 13.71;
        let phase = t * (0.25 + hash(seed, 4.0) * 0.35) + seed;

        let x = hash(seed, 1.0) * wf + phase.sin() * 2.0;
        let y = hf * (0.48 + hash(seed, 2.0) * 0.39) + phase.cos() * 1.5;

        let pulse = (phase.sin() * 0.5 + 0.5).powi(3);

        if pulse > 0.35 {
            put(
                canvas,
                x,
                y,
                rgb(
                    180 + (pulse * 75.0) as u8,
                    135 + (pulse * 95.0) as u8,
                    65 + (pulse * 30.0) as u8,
                ),
            );
        }
    }

    // ============================================================
    // 23. МУЗЫКАЛЬНЫЕ АКЦЕНТЫ
    // ============================================================

    // Бас — свет в окнах и волны в лужах.
    if bass > 0.05 {
        for &wx in &window_positions {
            put(
                canvas,
                wx + window_w * 0.5,
                window_y + window_h * 0.5,
                rgb(255, 205, 121),
            );
        }
    }

    // Средние частоты — ветер в цветах и белье.
    // Высокие частоты — дополнительные золотые капли.
    for i in 0..(treble * 14.0) as usize {
        let seed = i as f64 * 31.7;

        let x = hash(seed, 12.0) * wf;
        let y = hf * 0.5 + hash(seed, 13.0) * hf * 0.3;

        let flicker = (t * 2.0 + seed).sin().abs();

        if flicker > 0.65 {
            put(canvas, x, y, rgb(205, 155, 91));
        }
    }

    // ============================================================
    // 24. ЗАТЕМНЕНИЕ КРАЁВ — СТАРАЯ ФОТОГРАФИЯ
    // ============================================================

    for y in 0..h {
        for x in 0..w {
            let dx = (x as f64 / wf - 0.5).abs() * 2.0;
            let dy = (y as f64 / hf - 0.5).abs() * 2.0;

            let vignette = (dx * dx * 0.10 + dy * dy * 0.08)
                .clamp(0.0, 0.22);

            if vignette > 0.01
                && hash(x as f64, y as f64) < vignette * 0.22
            {
                put(
                    canvas,
                    x as f64,
                    y as f64,
                    rgb(38, 38, 43),
                );
            }
        }
    }
}

pub fn draw_lifecycle_rose(
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    t: f64,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    if w < 20 || h < 12 || canvas.len() < w * h {
        return;
    }

    let wf = w as f64;
    let hf = h as f64;
    let tau = std::f64::consts::TAU;

    let bass = bass.clamp(0.0, 1.0);
    let mid = mid.clamp(0.0, 1.0);
    let treble = treble.clamp(0.0, 1.0);

    let rgb = |r: f64, g: f64, b: f64| {
        Color::Rgb(
            r.clamp(0.0, 255.0) as u8,
            g.clamp(0.0, 255.0) as u8,
            b.clamp(0.0, 255.0) as u8,
        )
    };

    let smooth = |a: f64, b: f64, x: f64| -> f64 {
        if b <= a {
            return if x >= b { 1.0 } else { 0.0 };
        }
        let v = ((x - a) / (b - a)).clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };

    let smoother = |a: f64, b: f64, x: f64| -> f64 {
        if b <= a {
            return if x >= b { 1.0 } else { 0.0 };
        }
        let v = ((x - a) / (b - a)).clamp(0.0, 1.0);
        v * v * v * (v * (v * 6.0 - 15.0) + 10.0)
    };

    let mix = |a: (f64, f64, f64), b: (f64, f64, f64), k: f64| {
        let k = k.clamp(0.0, 1.0);
        (
            a.0 + (b.0 - a.0) * k,
            a.1 + (b.1 - a.1) * k,
            a.2 + (b.2 - a.2) * k,
        )
    };

    let hash = |n: f64| -> f64 {
        (n.sin() * 43758.5453).fract().abs()
    };

    let cycle = (t / 32.0).rem_euclid(1.0);

    // ─── ЖИЗНЕННЫЙ ЦИКЛ ───
    let growth = smoother(0.015, 0.25, cycle) * (1.0 - smoother(0.86, 0.965, cycle));
    let bloom_open = smoother(0.18, 0.34, cycle);
    let bloom_close = smoother(0.55, 0.76, cycle);
    let bloom = bloom_open * (1.0 - bloom_close);
    let death = smoother(0.57, 0.84, cycle);
    let plant_fade = 1.0 - smoother(0.87, 0.97, cycle);
    let fall = smoother(0.60, 0.88, cycle);
    let audio_bloom = 1.0 + bass * 0.15;
    let wind = (t * 0.65).sin() * (0.7 + mid * 1.8);
    let fall_angle = fall * 1.18;

    // ═══════════════════════════════════════════════════════════
    // 1. ФОН: НЕБО, ЗВЁЗДЫ, ЗАКАТ
    // ═══════════════════════════════════════════════════════════
    for y in 0..h {
        let fy = y as f64 / hf;
        for x in 0..w {
            let fx = x as f64 / wf;
            let glow = (1.0 - ((fx - 0.5).abs() * 1.5)).clamp(0.0, 1.0);
            let dusk = smooth(0.15, 0.9, fy);

            let mut r = 15.0 + dusk * 30.0 + glow * 15.0;
            let mut g = 18.0 + dusk * 22.0 + glow * 8.0;
            let mut b = 30.0 + dusk * 15.0;

            // Звёзды в верхней трети
            if fy < 0.45 {
                let sh = hash(x as f64 * 137.3 + y as f64 * 251.7);
                if sh > 0.992 {
                    let tw = (t * 2.0 + sh * 100.0).sin() * 0.5 + 0.5;
                    let br = 80.0 + tw * 150.0;
                    r = br; g = br; b = br * 1.1;
                } else if sh > 0.965 {
                    let tw = (t * 1.3 + sh * 50.0).sin() * 0.5 + 0.5;
                    let br = 30.0 + tw * 60.0;
                    r += br * 0.3; g += br * 0.3; b += br * 0.5;
                }
            }

            plot_f64(canvas, w, h, x as f64, y as f64, rgb(r, g, b));
        }
    }

    // ─── СВЕЧЕНИЕ ───
    let glow_x = wf * 0.5;
    let glow_y = hf * 0.40;
    for y in 0..h {
        for x in 0..w {
            let dx = x as f64 - glow_x;
            let dy = (y as f64 - glow_y) * 0.8;
            let dist = (dx * dx + dy * dy).sqrt();
            let radius = hf * 0.38;
            if dist < radius {
                let power = (1.0 - dist / radius).powi(2) * (0.08 + bloom * 0.15) * plant_fade;
                plot_f64(canvas, w, h, x as f64, y as f64,
                    rgb(25.0 + power * 140.0, 18.0 + power * 42.0, 28.0 + power * 25.0));
            }
        }
    }

    // ═══════════════════════════════════════════════════════════
    // 2. ЗЕМЛЯ
    // ═══════════════════════════════════════════════════════════
    let ground_y = hf * 0.86;
    for y in (ground_y as usize)..h {
        let fy = (y as f64 - ground_y) / (hf - ground_y).max(1.0);
        for x in 0..w {
            let variation = hash(x as f64 * 12.31 + y as f64 * 4.71);
            plot_f64(canvas, w, h, x as f64, y as f64,
                rgb(32.0 + variation * 14.0 - fy * 5.0,
                    28.0 + variation * 11.0 - fy * 4.0,
                    24.0 + variation * 7.0 - fy * 2.0));
        }
    }

    for i in 0..40 {
        let seed = i as f64 * 17.13;
        let x = hash(seed) * wf;
        let y = ground_y + hash(seed + 5.0) * hf * 0.13;
        plot_f64(canvas, w, h, x, y, rgb(76.0, 65.0, 55.0));
    }

    // ═══════════════════════════════════════════════════════════
    // 3. СТЕБЕЛЬ (3D + шипы)
    // ═══════════════════════════════════════════════════════════
    let root_x = wf * 0.5;
    let root_y = ground_y + 1.0;
    let max_stem = hf * 0.56;

    let stem_base = mix((42.0, 95.0, 48.0), (78.0, 52.0, 38.0), death);
    let stem_light = mix((105.0, 155.0, 78.0), (135.0, 95.0, 60.0), death);
    let stem_dark = mix((22.0, 50.0, 26.0), (42.0, 28.0, 22.0), death);

    let stem_steps = 90;
    for i in 0..=stem_steps {
        let p = i as f64 / stem_steps as f64;
        let angle = fall_angle * p;
        let x = root_x + max_stem * growth * p * angle.sin() + wind * 0.65 * p * (1.0 - fall);
        let y = root_y - max_stem * growth * p * angle.cos();
        let fade = plant_fade;

        let shade = mix(stem_base, (22.0, 20.0, 25.0), 1.0 - fade);
        plot_f64(canvas, w, h, x, y, rgb(shade.0, shade.1, shade.2));

        if i % 2 == 0 {
            plot_f64(canvas, w, h, x + 1.0, y,
                rgb(stem_light.0 * fade, stem_light.1 * fade, stem_light.2 * fade));
        }
        if i % 3 == 0 {
            plot_f64(canvas, w, h, x - 1.0, y,
                rgb(stem_dark.0 * fade, stem_dark.1 * fade, stem_dark.2 * fade));
        }

        // Шипы
        if i % 12 == 5 && i > 15 && i < stem_steps - 15 {
            let side = if (i / 12) % 2 == 0 { 1.0 } else { -1.0 };
            let perp = angle + side * 0.6;
            for j in 1..=3 {
                plot_f64(canvas, w, h,
                    x + perp.cos() * j as f64 * 0.55,
                    y + perp.sin() * j as f64 * 0.55,
                    rgb(90.0 * fade, 52.0 * fade, 35.0 * fade));
            }
        }
    }

    // ═══════════════════════════════════════════════════════════
    // 4. ЛИСТЬЯ С ПРОЖИЛКАМИ
    // ═══════════════════════════════════════════════════════════
    for side in [-1.0_f64, 1.0] {
        for index in 0..2 {
            let p = 0.30 + index as f64 * 0.26;
            if growth < p * 0.65 { continue; }

            let angle_stem = fall_angle * p;
            let anchor_x = root_x + max_stem * growth * p * angle_stem.sin()
                + wind * 0.65 * p * (1.0 - fall);
            let anchor_y = root_y - max_stem * growth * p * angle_stem.cos();

            let leaf_length = hf * (0.11 + mid * 0.01) * (1.0 - death * 0.25) * growth;
            let angle = side * (0.65 + index as f64 * 0.15) + wind * 0.08 + fall * side * 0.7;

            let tip_x = anchor_x + angle.sin() * leaf_length;
            let tip_y = anchor_y - angle.cos() * leaf_length * 0.5;

            let leaf_color = mix((55.0, 108.0, 52.0), (100.0, 68.0, 42.0), death);
            let leaf_light = mix((85.0, 140.0, 65.0), (125.0, 85.0, 55.0), death);
            let fade = plant_fade;

            // Центральная прожилка
            draw_line_f64(canvas, w, h, anchor_x, anchor_y, tip_x, tip_y,
                rgb(45.0 * fade, 80.0 * fade, 35.0 * fade));

            for j in 0..=18 {
                let q = j as f64 / 18.0;
                let cx = anchor_x + (tip_x - anchor_x) * q;
                let cy = anchor_y + (tip_y - anchor_y) * q;
                let width = q * (1.0 - q).sqrt() * leaf_length * 0.45;
                let px = -angle.cos();
                let py = -angle.sin() * 0.5;

                for s in -6..=6 {
                    let offset = s as f64 / 6.0 * width;
                    let edge = (s as i32).abs() >= 5;
                    let leaf = if edge {
                        rgb(leaf_light.0 * fade, leaf_light.1 * fade, leaf_light.2 * fade)
                    } else {
                        rgb(leaf_color.0 * fade, leaf_color.1 * fade, leaf_color.2 * fade)
                    };
                    plot_f64(canvas, w, h, cx + px * offset, cy + py * offset, leaf);
                }

                // Боковые прожилки
                if j % 4 == 2 && j > 2 && j < 16 {
                    for sv in [-1.0, 1.0] {
                        plot_f64(canvas, w, h,
                            cx + px * width * sv * 1.3,
                            cy + py * width * sv * 1.3,
                            rgb(70.0 * fade, 95.0 * fade, 50.0 * fade));
                    }
                }
            }
        }
    }

    // ═══════════════════════════════════════════════════════════
    // 5. ЦВЕТОК
    // ═══════════════════════════════════════════════════════════
    let flower_x = root_x + max_stem * growth * fall_angle.sin()
        + wind * 0.65 * (1.0 - fall);
    let flower_y = root_y - max_stem * growth * fall_angle.cos()
        + fall * hf * 0.025;

    let bloom_scale = bloom * audio_bloom * (1.0 - death * 0.2);

    // Бутон (когда цветок ещё не раскрылся)
    if bloom_scale > 0.01 && bloom_scale < 0.32 {
        let bud_r = 1.5 + bloom_scale * 6.0;
        for dy in -4..=4 {
            for dx in -4..=4 {
                let dist = ((dx * dx + dy * dy) as f64).sqrt();
                if dist <= bud_r {
                    let inner = dist < bud_r * 0.5;
                    let c = if inner {
                        rgb(140.0 * plant_fade, 45.0 * plant_fade, 65.0 * plant_fade)
                    } else {
                        rgb(90.0 * plant_fade, 35.0 * plant_fade, 55.0 * plant_fade)
                    };
                    plot_f64(canvas, w, h,
                        flower_x + dx as f64,
                        flower_y + dy as f64 * 0.7, c);
                }
            }
        }
    }

    // Чашелистики
    for i in 0..6 {
        let a = i as f64 * tau / 6.0 + 0.5;
        let ex = flower_x + a.cos() * 3.8;
        let ey = flower_y + a.sin() * 2.8 + 2.0;
        draw_line_f64(canvas, w, h, flower_x, flower_y + 1.0, ex, ey,
            rgb(45.0 * plant_fade, 90.0 * plant_fade, 45.0 * plant_fade));
    }

    // ─── ЛЕПЕСТКИ: 5 СЛОЁВ ───
    let petal_length_base = hf * (0.07 + bloom_scale * 0.14) * bloom_scale;

    let layer_configs = [
        (11usize, 1.30, 1.20, 0.50),  // (count, radius, length_mult, width_factor)
        (10,      0.98, 1.00, 0.44),
        (8,       0.72, 0.82, 0.38),
        (6,       0.48, 0.66, 0.32),
        (4,       0.25, 0.52, 0.28),
    ];

    for (layer_idx, &(count, radius_mult, length_mult, width_factor)) in layer_configs.iter().enumerate() {
        let petal_length = petal_length_base * length_mult;

        for i in 0..count {
            let angle = i as f64 * tau / count as f64
                + layer_idx as f64 * 0.32
                + wind * 0.03
                + (t * 0.1 + i as f64 * 0.7).sin() * 0.02;

            let seed = i as f64 + layer_idx as f64 * 13.0;
            let length = petal_length * (1.0 + hash(seed) * 0.15);
            let width = length * width_factor;

            let base_x = flower_x + angle.cos() * radius_mult;
            let base_y = flower_y + angle.sin() * radius_mult * 0.55;
            let drop = death * length * 0.55;

            for step in 0..=20 {
                let u = step as f64 / 20.0;
                let center_dist = u * length;
                let cx = base_x + angle.cos() * center_dist;
                let cy = base_y + angle.sin() * center_dist * 0.55 + drop * u * u;

                let petal_width = width * u.sqrt() * (1.0 - u).sqrt()
                    * (0.35 + bloom_scale * 0.9);
                let perp_x = -angle.sin();
                let perp_y = angle.cos();

                // Базовый цвет по слою (внешние светлее, внутренние темнее)
                let base_color = match layer_idx {
                    0 => (215.0, 95.0, 110.0),
                    1 => (200.0, 78.0, 98.0),
                    2 => (180.0, 60.0, 82.0),
                    3 => (160.0, 45.0, 68.0),
                    _ => (140.0, 35.0, 58.0),
                };

                // Градиент от основания к кончику
                let light = 0.65 + u * 0.35;
                let shade = (base_color.0 * light, base_color.1 * light, base_color.2 * light);

                // Смешивание с увядшим
                let dead = (
                    105.0 - layer_idx as f64 * 8.0,
                    60.0 - layer_idx as f64 * 4.0,
                    48.0 - layer_idx as f64 * 3.0,
                );
                let fc = mix(shade, dead, death);

                // Рисуем ширину лепестка
                for side in -5..=5 {
                    let offset = side as f64 / 5.0 * petal_width;
                    let edge = (side as i32).abs() >= 5;
                    let final_c = if edge {
                        // Rim light на краю
                        rgb(
                            (fc.0 * 1.15 + 25.0).min(255.0) * plant_fade,
                            (fc.1 * 1.10 + 15.0).min(255.0) * plant_fade,
                            (fc.2 * 1.10 + 15.0).min(255.0) * plant_fade,
                        )
                    } else {
                        rgb(fc.0 * plant_fade, fc.1 * plant_fade, fc.2 * plant_fade)
                    };
                    plot_f64(canvas, w, h,
                        cx + perp_x * offset,
                        cy + perp_y * offset * 0.55,
                        final_c);
                }

                // Central midrib (продольная прожилка)
                if step % 3 == 0 {
                    plot_f64(canvas, w, h, cx, cy,
                        rgb(
                            (fc.0 * 1.2 + 20.0).min(255.0) * plant_fade,
                            (fc.1 * 1.2 + 20.0).min(255.0) * plant_fade,
                            (fc.2 * 1.2 + 20.0).min(255.0) * plant_fade,
                        ));
                }
            }
        }
    }

    // Сердце розы + тычинки
    let center_color = mix((100.0, 22.0, 40.0), (62.0, 45.0, 38.0), death);
    for i in 0..32 {
        let a = i as f64 * 2.399963;
        let r = (i as f64 / 32.0).sqrt() * (1.0 + bloom_scale * 2.2);
        plot_f64(canvas, w, h,
            flower_x + a.cos() * r,
            flower_y + a.sin() * r * 0.6,
            rgb(center_color.0 * plant_fade, center_color.1 * plant_fade, center_color.2 * plant_fade));
    }

    if bloom_scale > 0.12 {
        let gold = (1.0 - death) * plant_fade;
        for i in 0..10 {
            let a = i as f64 * tau / 10.0;
            let radius = 1.2 + bass * 1.5;
            plot_f64(canvas, w, h,
                flower_x + a.cos() * radius,
                flower_y + a.sin() * radius * 0.6,
                rgb(255.0 * gold, 185.0 * gold, 85.0 * gold));
        }
    }

    // Капли росы на лепестках
    if bloom > 0.5 && bloom_scale > 0.3 && death < 0.5 {
        for i in 0..8 {
            let seed = i as f64 * 41.2;
            let a = hash(seed) * tau;
            let r = 2.0 + hash(seed + 1.0) * 5.0 * bloom_scale;
            let dx = flower_x + a.cos() * r;
            let dy = flower_y + a.sin() * r * 0.55;
            let f = (1.0 - death) * plant_fade;
            plot_f64(canvas, w, h, dx, dy, rgb(220.0 * f, 240.0 * f, 255.0 * f));
        }
    }

    // ═══════════════════════════════════════════════════════════
    // 6. ПАДАЮЩИЕ ЛЕПЕСТКИ (формованные)
    // ═══════════════════════════════════════════════════════════
    for i in 0..20 {
        let seed = i as f64 * 19.31;
        let start = 0.60 + hash(seed) * 0.15;
        let end = start + 0.25;
        let age = ((cycle - start) / (end - start)).clamp(0.0, 1.0);
        if cycle < start || cycle > end { continue; }

        let fade = 1.0 - smooth(0.75, 1.0, age);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };

        let origin_x = flower_x + (hash(seed + 2.0) - 0.5) * 6.0;
        let origin_y = flower_y;
        let distance = age * age;

        let x = origin_x
            + side * distance * (6.0 + hash(seed + 4.0) * 10.0)
            + (age * tau * 2.0 + seed).sin() * 2.5;
        let y = origin_y + distance * (ground_y - flower_y) * 0.85;

        let rotation = t * 1.3 + seed + age * tau;
        let pc = mix((200.0, 75.0, 90.0), (108.0, 62.0, 45.0), death);
        let cos_r = rotation.cos();
        let sin_r = rotation.sin();

        // Маленькая форма лепестка (2×3 пикселя с поворотом)
        for px_off in -1..=1 {
            for py_off in 0..=1 {
                let rx = px_off as f64 * cos_r - py_off as f64 * sin_r;
                let ry = px_off as f64 * sin_r + py_off as f64 * cos_r;
                plot_f64(canvas, w, h, x + rx * 0.6, y + ry * 0.6,
                    rgb(pc.0 * fade, pc.1 * fade, pc.2 * fade));
            }
        }
    }

    // ═══════════════════════════════════════════════════════════
    // 7. ПЕПЕЛ
    // ═══════════════════════════════════════════════════════════
    let ash_power = smooth(0.60, 0.69, cycle) * (1.0 - smooth(0.88, 0.96, cycle));
    for i in 0..140 {
        let seed = i as f64 * 23.71;
        let start = 0.62 + hash(seed) * 0.19;
        let end = 0.94;
        if cycle < start || cycle > end { continue; }

        let age = ((cycle - start) / (end - start)).clamp(0.0, 1.0);
        let fade = (1.0 - smooth(0.58, 1.0, age)) * ash_power;
        if fade < 0.025 { continue; }

        let angle = hash(seed + 1.0) * tau;
        let speed = 2.0 + hash(seed + 2.0) * 10.0;
        let ox = flower_x + (hash(seed + 3.0) - 0.5) * 8.0;
        let oy = flower_y + (hash(seed + 4.0) - 0.5) * 6.0;

        let drift = age * speed;
        let px = ox + angle.cos() * drift + (age * 8.0 + seed).sin() * age * 2.5;
        let py = oy + angle.sin() * drift
            - age * (3.0 + hash(seed + 5.0) * 9.0)
            + age * age * 6.0;

        let shade = (22.0 + hash(seed + 6.0) * 38.0) * fade;
        let ash = rgb(shade * 0.85, shade * 0.62, shade);
        plot_f64(canvas, w, h, px, py, ash);

        if i % 3 == 0 {
            draw_line_f64(canvas, w, h, px, py,
                px - angle.cos() * 2.0, py - angle.sin() * 2.0, ash);
        }

        if i % 13 == 0 && fade > 0.15 {
            plot_f64(canvas, w, h, px, py, rgb(110.0 * fade, 28.0 * fade, 38.0 * fade));
        }
    }

    // ═══════════════════════════════════════════════════════════
    // 8. ПЫЛЬ ВОКРУГ РОСТКА
    // ═══════════════════════════════════════════════════════════
    let sprout_dust = smooth(0.01, 0.12, cycle) * (1.0 - smooth(0.19, 0.29, cycle));
    for i in 0..30 {
        let seed = i as f64 * 14.91;
        let angle = hash(seed) * tau;
        let radius = 2.0 + hash(seed + 2.0) * 9.0;
        let x = root_x + angle.cos() * radius * sprout_dust;
        let y = ground_y - smooth(0.01, 0.22, cycle) * hash(seed + 3.0) * 8.0
            + angle.sin() * radius * 0.4;
        let fade = sprout_dust * (0.4 + hash(seed + 4.0) * 0.6);
        if fade > 0.05 {
            plot_f64(canvas, w, h, x, y,
                rgb(90.0 * fade, 115.0 * fade, 65.0 * fade));
        }
    }

    // ═══════════════════════════════════════════════════════════
    // 9. МУЗЫКАЛЬНЫЕ ЧАСТИЦЫ, СВЕТЛЯЧКИ, РЕАКЦИЯ
    // ═══════════════════════════════════════════════════════════
    let particle_count = 15 + (treble * 25.0) as usize;
    for i in 0..particle_count {
        let seed = i as f64 * 31.73;
        let speed = 0.3 + hash(seed) * 0.5;
        let phase = (t * speed + seed).sin();
        let x = hash(seed + 1.0) * wf + (t * 0.4 + seed).sin() * 2.5;
        let y = ground_y - (0.5 + phase * 0.5) * hf * 0.75;
        let pulse = (t * 1.5 + seed).sin().abs();
        if pulse > 0.5 {
            plot_f64(canvas, w, h, x, y,
                rgb(160.0 + pulse * 75.0, 108.0 + pulse * 70.0, 75.0 + pulse * 35.0));
        }
    }

    for i in 0..10 {
        let seed = i as f64 * 41.7;
        let phase = t * (0.4 + hash(seed) * 0.3) + seed;
        let x = hash(seed + 3.0) * wf + phase.sin() * 2.5;
        let y = hf * (0.35 + hash(seed + 4.0) * 0.4) + phase.cos() * 1.8;
        let brightness = phase.sin().abs().powi(3);
        if brightness > 0.3 {
            plot_f64(canvas, w, h, x, y,
                rgb(210.0, 145.0 + brightness * 80.0, 65.0 + brightness * 40.0));
        }
    }

    if bass > 0.12 && bloom > 0.2 {
        let pulse = bass * 0.8 + (t * 2.0).sin().abs() * 0.2;
        for i in 0..14 {
            let a = i as f64 * tau / 14.0;
            let radius = hf * 0.14 + pulse * 3.5;
            let x = flower_x + a.cos() * radius;
            let y = flower_y + a.sin() * radius * 0.5;
            let fade = (1.0 - death) * plant_fade;
            plot_f64(canvas, w, h, x, y,
                rgb(160.0 * fade, (60.0 + pulse * 60.0) * fade, (72.0 + pulse * 48.0) * fade));
        }
    }

    for i in 0..(treble * 12.0) as usize {
        let seed = i as f64 * 17.91;
        let a = t * 1.4 + seed;
        let radius = 3.0 + hash(seed) * hf * 0.14;
        let x = flower_x + a.cos() * radius;
        let y = flower_y + a.sin() * radius * 0.5;
        if hash(seed + t) > 0.4 && bloom > 0.1 {
            plot_f64(canvas, w, h, x, y,
                rgb(255.0 * plant_fade, 190.0 * plant_fade, 124.0 * plant_fade));
        }
    }

    // ─── Трава + линия земли ───
    draw_line_f64(canvas, w, h, 0.0, ground_y, wf, ground_y, rgb(75.0, 62.0, 48.0));
    for i in 0..(wf * 0.65) as usize {
        let seed = i as f64 * 9.17;
        let x = hash(seed) * wf;
        let y = ground_y + hash(seed + 2.0) * hf * 0.13;
        let height = 1.0 + hash(seed + 4.0) * 5.0;
        let sway = (t * 0.8 + seed).sin() * (0.5 + mid);
        draw_line_f64(canvas, w, h, x, y, x + sway, y - height, rgb(68.0, 91.0, 53.0));
    }
}
