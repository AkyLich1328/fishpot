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
