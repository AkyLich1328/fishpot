use ratatui::{layout::Rect, style::{Color, Style}, text::{Line, Span}, widgets::{Block, BorderType, Paragraph}, Frame};
use crate::app::App;
use crate::config::parse_hex;
use crate::viz::*;

pub fn render_visualizer(f: &mut Frame, app: &App, area: Rect) {
    let active_border = parse_hex(&app.config.theme.active_border);
    let title = match app.viz_mode {
        0 => " 3D Сфера ",
        1 => " Радиальные волны ",
        2 => " Туннель ",
        3 => " Матрица ",
        4 => " RGB Череп ",
        5 => " ДНК ",
        6 => " Аквариум ",
        7 => " Ночной поезд ",
        8 => " 3D Океан ",
        9 => " Черная дыра ",
        10 => " Плазма ",
        11 => " Спирограф ",
        12 => " Варп-прыжок ",
        13 => " Слияние визуализаторов ",
        14 => " Снежный Барс ",
        15 => " Реактор ",
        16 => " Космический импульс",
        17 => " Сердце",
        18 => " Обложка ",
        19 => "Багрянный глаз",
        20 => "Тишина",
        21 => "Роза",
        _ => " Визуализатор ",
    };

    let block = Block::bordered()
        .title(title)
        .title_alignment(ratatui::layout::Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(active_border))
        .style(Style::default().bg(Color::Rgb(10, 10, 15)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let data = app.audio_data.lock().unwrap();
    let freqs: Vec<f64> = if data.len() == 32 {
        data.iter().map(|&x| x as f64 / 255.0).collect()
    } else {
        (0..32)
            .map(|i| {
                let t = app.viz_time;
                let f = i as f64;
                ((t * 5.0 + f * 0.3).sin() * 0.5 + 0.5) * ((t * 2.0 + f * 0.1).cos() * 0.5 + 0.5)
            })
            .collect()
    };

    let bass: f64 = freqs[0..8].iter().sum::<f64>() / 8.0;
    let mid: f64 = freqs[8..20].iter().sum::<f64>() / 12.0;
    let treble: f64 = freqs[20..32].iter().sum::<f64>() / 12.0;

    // Визуализаторы на основе символов (не Брайля) отрисовываются сразу

    if app.viz_mode == 18 {
        render_cover_art(f, app, inner, bass, mid, treble);
        return;
    }

    if app.viz_mode == 7 {
        render_train(f, inner, app.viz_time, bass, mid, treble);
        return;
    }
    if app.viz_mode == 6 {
        render_aquarium(f, inner, app.viz_time, bass, treble);
        return;
    }
    if app.viz_mode == 3 {
        render_matrix_rain(f, inner, app.viz_time, bass, treble);
        return;
    }
    if app.viz_mode == 4 {
        render_skull(f, inner, app.viz_time, bass, treble);
        return;
    }

    let w = inner.width as usize * 2;
    let h = inner.height as usize * 4;
    let mut canvas = vec![(0u8, Color::Reset); w * h];

    // --- ЛОГИКА РЕЖИМА СЛИЯНИЯ ---
    if app.viz_mode == 13 {
        let viz_list = [0, 1, 2,5, 8, 9, 10, 11, 12, 14,15,16,17, 19,20,21];
        let cycle_time = 15.0;
        let transition_time = 4.0; // Переход теперь чуть быстрее

        let total_time = app.viz_time;
        let index = (total_time / cycle_time) as usize % viz_list.len();
        let next_index = (index + 1) % viz_list.len();
        let time_in_cycle = total_time % cycle_time;

        if time_in_cycle > (cycle_time - transition_time) {
            // Прогресс перехода от 0.0 до 1.0
            let mut progress = (time_in_cycle - (cycle_time - transition_time)) / transition_time;

            // ТЕХНО-ФИШКА 1: Если бьет бас, переход ускоряется
            if bass > 0.6 {
                progress = (progress * 1.5).min(1.0);
            }

            let mode_a = viz_list[index];
            let mode_b = viz_list[next_index];

            let mut canvas_a = vec![(0u8, Color::Reset); w * h];
            let mut canvas_b = vec![(0u8, Color::Reset); w * h];

            draw_mode(mode_a, &mut canvas_a, w, h, app, &freqs, bass, mid, treble);
            draw_mode(mode_b, &mut canvas_b, w, h, app, &freqs, bass, mid, treble);

            // Каждые несколько кадров картинка "дергается" в сторону
            let glitch_x = if (app.tick / 2) % 10 == 0 {
                ((app.tick * 13) % 10) as i32 - 5 // Сдвиг от -5 до +5
            } else {
                0
            };

            for y in 0..h {
                for x in 0..w {
                    // Применяем глитч-сдвиг (с защитой от выхода за границы)
                    let src_x = (x as i32 - glitch_x).clamp(0, w as i32 - 1) as usize;
                    let idx = y * w + src_x;

                    let (on_a, col_a) = canvas_a[idx];
                    let (on_b, col_b) = canvas_b[idx];

                    // Если оба визуализатора в этой точке активны
                    if on_a > 0 && on_b > 0 {
                        let mixed = blend_techno(col_a, col_b, progress, x, y);
                        canvas[y * w + x] = (1, mixed);
                    } else if on_a > 0 {
                        // Старый визуализатор распадается на пиксели
                        if progress < (0.9 - (x as f64 / w as f64) * 0.3) {
                            // Волна распада слева направо
                            canvas[y * w + x] = (1, fade_color(col_a, 1.0 - progress));
                        }
                    } else if on_b > 0 {
                        // Новый визуализатор собирается из шума
                        if progress > (x as f64 / w as f64) * 0.3 {
                            canvas[y * w + x] = (1, fade_color(col_b, progress));
                        }
                    }
                }
            }
        } else {
            let mode_a = viz_list[index];
            draw_mode(mode_a, &mut canvas, w, h, app, &freqs, bass, mid, treble);
        }
    } else {
        // --- ОБЫЧНЫЕ РЕЖИМЫ ---
        match app.viz_mode {
            0 => draw_sphere(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            1 => draw_radial(&mut canvas, w, h, app.viz_time, &freqs),
            2 => draw_tunnel(&mut canvas, w, h, app.viz_time, &freqs, bass),
            5 => draw_dna(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            8 => draw_ocean(&mut canvas, w, h, app.viz_time, bass, mid),
            9 => draw_black_hole(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            10 => draw_plasma(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            11 => draw_spirograph(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            12 => draw_warp(&mut canvas, w, h, app.viz_time, bass, treble),
            14 => draw_cat(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            15 => draw_reactore(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            16 => draw_cosmic_pulse(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            17 => draw_heart(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            19 => draw_crimson_eye(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            20 => draw_summer_memories(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            21 => draw_lifecycle_rose(&mut canvas, w, h, app.viz_time, bass, mid, treble),
            _ => {}
        }
    }

    // Конвертация в Брайль
    let mut lines = Vec::new();
    for y in 0..inner.height {
        let mut spans = Vec::new();
        for x in 0..inner.width {
            let mut code = 0x2800;
            let mut col = Color::Reset;
            let mut has = false;
            for dy in 0..4 {
                for dx in 0..2 {
                    let idx = (x as usize * 2 + dx) + (y as usize * 4 + dy) * w;
                    if canvas[idx].0 > 0 {
                        code |= braille(dx as u8, dy as u8);
                        col = canvas[idx].1;
                        has = true;
                    }
                }
            }
            spans.push(if has {
                Span::styled(
                    char::from_u32(code).unwrap_or(' ').to_string(),
                    Style::default().fg(col),
                )
            } else {
                Span::raw(" ")
            });
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), inner);
}


pub fn render_ambient_effect(
    f: &mut Frame,
    app: &App,
    skip: Rect,
) {
    let area = f.area();
    let buf = f.buffer_mut();

    if area.width == 0 || area.height == 0 {
        return;
    }

    for p in &app.ambient_particles {
        // Проверяем координаты
        if !(0.0..1.0).contains(&p.x)
            || !(0.0..1.0).contains(&p.y)
        {
            continue;
        }

        let x = area.x
            + (p.x * area.width.saturating_sub(1) as f64) as u16;

        let y = area.y
            + (p.y * area.height.saturating_sub(1) as f64) as u16;

        if skip.contains((x, y).into()) {
            continue;
        }

        let Some(cell) = buf.cell_mut((x, y)) else {
            continue;
        };

        // Не перезаписываем существующий интерфейс
        if cell.symbol() != " " {
            continue;
        }

        // Нормализуем время жизни
        let life = p.life.clamp(0.0, 1.0);

        if life <= 0.01 {
            continue;
        }

        // ------------------------------------------------
        // 1. SATURATION
        // ------------------------------------------------

        let saturation = if p.is_heavy {
            0.75
        } else {
            0.48
        };

        // ------------------------------------------------
        // 2. FADE
        // ------------------------------------------------

        let fade = if p.is_heavy {
            life.powf(0.65)
        } else {
            life.powf(1.5)
        };

        // ------------------------------------------------
        // 3. SUBTLE FLICKER
        // ------------------------------------------------

        let flicker = if p.is_heavy {
            0.94
        } else {
            0.85
        };

        let brightness = (fade * flicker).clamp(0.0, 1.0);

        // ------------------------------------------------
        // 4. COLOR
        // ------------------------------------------------

        let (r, g, b) = hsv_to_rgb(
            p.hue,
            saturation,
            brightness,
        );

        // ------------------------------------------------
        // 5. SYMBOL
        // ------------------------------------------------

        let mut symbol_buf = [0u8; 4];
        let symbol = p.ch.encode_utf8(&mut symbol_buf);

        cell.set_symbol(symbol);
        cell.set_fg(Color::Rgb(r, g, b));
    }
}

pub fn draw_mode(
    mode: usize,
    canvas: &mut [(u8, Color)],
    w: usize,
    h: usize,
    app: &App,
    freqs: &[f64],
    bass: f64,
    mid: f64,
    treble: f64,
) {
    match mode {
        0 => draw_sphere(canvas, w, h, app.viz_time, bass, mid, treble),
        1 => draw_radial(canvas, w, h, app.viz_time, freqs),
        2 => draw_tunnel(canvas, w, h, app.viz_time, freqs, bass),
        5 => draw_dna(canvas, w, h, app.viz_time, bass, mid,treble),
        8 => draw_ocean(canvas, w, h, app.viz_time, bass, mid),
        9 => draw_black_hole(canvas, w, h, app.viz_time, bass, mid, treble),
        10 => draw_plasma(canvas, w, h, app.viz_time, bass, mid, treble),
        11 => draw_spirograph(canvas, w, h, app.viz_time, bass, mid, treble),
        12 => draw_warp(canvas, w, h, app.viz_time, bass, treble),
        14 => draw_cat(canvas, w, h, app.viz_time, bass, mid, treble),
        15 => draw_reactore(canvas, w, h, app.viz_time, bass, mid, treble),
        16 => draw_cosmic_pulse(canvas, w, h, app.viz_time, bass, mid, treble),
        17 => draw_heart(canvas, w, h, app.viz_time, bass, mid, treble),
        19 => draw_crimson_eye(canvas, w, h, app.viz_time, bass, mid, treble),
        20 => draw_summer_memories(canvas, w, h, app.viz_time, bass, mid, treble),
        21 => draw_lifecycle_rose(canvas, w, h, app.viz_time, bass, mid, treble),
        _ => {}
    }
}

pub fn fade_color(color: Color, factor: f64) -> Color {
    match color {
        Color::Rgb(r, g, b) => Color::Rgb(
            (r as f64 * factor).clamp(0.0, 255.0) as u8,
            (g as f64 * factor).clamp(0.0, 255.0) as u8,
            (b as f64 * factor).clamp(0.0, 255.0) as u8,
        ),
        c => c, // Если цвет не RGB (например, Reset), возвращаем как есть
    }
}

pub fn blend_techno(c1: Color, c2: Color, progress: f64, x: usize, _y: usize) -> Color {
    let (r1, g1, b1) = match c1 {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (0, 0, 0),
    };
    let (r2, g2, b2) = match c2 {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (0, 0, 0),
    };

    // Базовая интерполяция
    let mut r = (r1 as f64 * (1.0 - progress) + r2 as f64 * progress) as i32;
    let mut g = (g1 as f64 * (1.0 - progress) + g2 as f64 * progress) as i32;
    let mut b = (b1 as f64 * (1.0 - progress) + b2 as f64 * progress) as i32;

    // Хроматическая аберрация: на пике перехода (progress ~ 0.5)
    // каналы R и B "разъезжаются" в стороны
    let aberration = ((std::f64::consts::PI * progress).sin() * 30.0) as i32;

    // Сдвигаем красный канал вправо, синий влево (зависит от координаты X)
    let shift = (x as i32 % 10) - 5;
    if aberration > 0 {
        r = (r + aberration + shift).clamp(0, 255);
        b = (b - aberration + shift).clamp(0, 255);
    }

    // Неоновый буст: делаем цвета более "кислотными"
    let max_c = r.max(g).max(b);
    if max_c > 100 {
        // Подмешиваем магнету и циан
        let is_transition_peak = progress > 0.4 && progress < 0.6;
        if is_transition_peak {
            r = (r as f64 * 1.5).min(255.0) as i32; // Красный/Магента
            g = (g as f64 * 0.5) as i32; // Гасим зеленый
            b = (b as f64 * 1.5).min(255.0) as i32; // Синий/Циан
        }
    }

    Color::Rgb(r as u8, g as u8, b as u8)
}

pub fn render_cover_art(
    f: &mut Frame,
    app: &App,
    area: Rect,
    bass: f64,
    mid: f64,
    treble: f64,
) {
    use crate::app::state::CoverState;
    use ratatui::style::{Color, Style};
    use ratatui::widgets::Paragraph;

    match (&app.cover_state, &app.cover_image, &app.current) {
        (CoverState::Loaded, Some(img), Some(track)) => {
            let cached = crate::services::cover::prepare_cached(
                &track.id,
                img,
                area.width,
                area.height,
            );
            let art = crate::services::cover::render_reactive(
                &cached,
                bass,
                mid,
                treble,
                app.viz_time,
            );
            f.render_widget(Paragraph::new(art.lines), area);
        }
        (CoverState::Loading, _, _) => {
            f.render_widget(
                Paragraph::new("🎵 загрузка обложки...")
                    .alignment(ratatui::layout::Alignment::Center)
                    .style(Style::default().fg(Color::DarkGray)),
                area,
            );
        }
        (CoverState::Failed, _, _) => {
            f.render_widget(
                Paragraph::new("🎵 обложка не найдена")
                    .alignment(ratatui::layout::Alignment::Center)
                    .style(Style::default().fg(Color::DarkGray)),
                area,
            );
        }
        _ => {
            f.render_widget(
                Paragraph::new("🎵 ничего не играет")
                    .alignment(ratatui::layout::Alignment::Center)
                    .style(Style::default().fg(Color::DarkGray)),
                area,
            );
        }
    }
}