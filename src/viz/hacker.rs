use ratatui::{layout::Rect, style::{Color, Style}, text::{Line, Span}, widgets::Paragraph, Frame};

//===Матрица====
pub fn render_matrix_rain(f: &mut Frame, area: Rect, t: f64, bass: f64, treble: f64) {
    let width = area.width as usize;
    let height = area.height as usize;
    let mut grid = vec![vec![(' ', Color::Reset); width]; height];

    let chars = vec![
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F', 'X', 'Y',
        'Z', '@', '#', '$', '%', '&', '*', '+', '=', '?', '!', 'ア', 'イ', 'ウ', 'エ', 'オ', 'カ',
        'キ', 'ク', 'ケ', 'コ',
    ];

    let speed_mult = 1.0 + bass * 5.0;
    let trail_len = (5.0 + treble * 15.0) as isize;

    for x in 0..width {
        let seed = x as f64 * 1.618;
        let col_speed = (seed.sin() * 0.5 + 0.5) * 2.0 + 1.0;
        let head_y = ((t * speed_mult * col_speed + seed * 10.0) % (height as f64 + 20.0)) as isize;
        let hue = (t * 0.5 + x as f64 * 0.05) % 1.0;
        let r = ((hue * std::f64::consts::PI * 2.0).sin() * 127.0 + 128.0) as u8;
        let g = (((hue + 0.33) * std::f64::consts::PI * 2.0).sin() * 127.0 + 128.0) as u8;
        let b = (((hue + 0.66) * std::f64::consts::PI * 2.0).sin() * 127.0 + 128.0) as u8;

        for y in 0..height {
            let y_isize = y as isize;
            if head_y >= y_isize && head_y - y_isize < trail_len {
                let dist = head_y - y_isize;
                let char_idx = ((x * 17 + y * 31 + (t * 20.0) as usize) % chars.len()) as usize;
                let ch = chars[char_idx];
                let col = if dist == 0 {
                    Color::White
                } else if dist < 3 {
                    Color::Rgb(r, g, b)
                } else {
                    let fade = 1.0 - (dist as f64 / trail_len as f64);
                    Color::Rgb(
                        (r as f64 * fade * 0.5) as u8,
                        (g as f64 * fade * 0.5) as u8,
                        (b as f64 * fade * 0.5) as u8,
                    )
                };
                grid[y][x] = (ch, col);
            }
        }
    }

    let mut lines = Vec::new();
    for y in 0..height {
        let mut spans = Vec::new();
        for x in 0..width {
            let (ch, col) = grid[y][x];
            spans.push(Span::styled(ch.to_string(), Style::default().fg(col)));
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), area);
}

//===Череп====
pub fn render_skull(f: &mut Frame, area: Rect, t: f64, bass: f64, treble: f64) {
    let width = area.width as usize;
    let height = area.height as usize;

    let raw_mask = vec![
        r#"       .-"      "-.       "#,
        r#"      /            \      "#,
        r#"     |              |     "#,
        r#"     |,  .-.  .-.  ,|     "#,
        r#"     | )(__/  \__)( |     "#,
        r#"     |/     /\     \|     "#,
        r#"     (_     ^^     _)     "#,
        r#"      \__|IIIIII|__/      "#,
        r#"       | \IIIIII/ |       "#,
        r#"       \          /       "#,
        r#"      `--------`          "#,
    ];

    let mask_h = raw_mask.len();
    let mask_w = raw_mask[0].len();
    let scale_y = (height as f64 / mask_h as f64).floor() as usize;
    let scale_x = (width as f64 / mask_w as f64).floor() as usize;
    let scale = scale_y.min(scale_x).max(1);
    let scaled_w = mask_w * scale;
    let scaled_h = mask_h * scale;
    let start_x = (width as i32 - scaled_w as i32) / 2;
    let start_y = (height as i32 - scaled_h as i32) / 2;
    let chars = [
        '0', '1', 'X', 'Z', '#', '$', '%', '&', '@', 'ア', 'カ', 'サ', '█', '▓',
    ];

    let mut lines = Vec::new();
    for y in 0..height {
        let mut spans = Vec::new();
        for x in 0..width {
            let mx = (x as i32 - start_x) / scale as i32;
            let my = (y as i32 - start_y) / scale as i32;

            if mx >= 0 && mx < mask_w as i32 && my >= 0 && my < mask_h as i32 {
                let mask_char = raw_mask[my as usize]
                    .chars()
                    .nth(mx as usize)
                    .unwrap_or(' ');
                if mask_char == ' ' {
                    let rain_y = ((t * 10.0 + x as f64 * 3.5) % height as f64) as usize;
                    if y == rain_y {
                        let char_idx =
                            ((x * 17 + y * 31 + (t * 20.0) as usize) % chars.len()) as usize;
                        spans.push(Span::styled(
                            chars[char_idx].to_string(),
                            Style::default().fg(Color::Rgb(0, 60, 0)),
                        ));
                    } else {
                        spans.push(Span::raw(" "));
                    }
                } else if mask_char == 'I' {
                    let col = if treble > 0.5 {
                        Color::White
                    } else {
                        Color::Cyan
                    };
                    spans.push(Span::styled("I".to_string(), Style::default().fg(col)));
                } else if mask_char == '^' || mask_char == '_' {
                    let col = if bass > 0.3 {
                        Color::Red
                    } else {
                        Color::Rgb(150, 0, 0)
                    };
                    spans.push(Span::styled(
                        mask_char.to_string(),
                        Style::default().fg(col),
                    ));
                } else {
                    let hue = (t * 0.3 + y as f64 * 0.05) % 1.0;
                    let r = ((hue * std::f64::consts::PI * 2.0).sin() * 127.0 + 128.0) as u8;
                    let g =
                        (((hue + 0.33) * std::f64::consts::PI * 2.0).sin() * 127.0 + 128.0) as u8;
                    let b =
                        (((hue + 0.66) * std::f64::consts::PI * 2.0).sin() * 127.0 + 128.0) as u8;
                    let char_to_draw = if treble > 0.7 && (x + y) % 7 == 0 {
                        let char_idx =
                            ((x * 13 + y * 37 + (t * 15.0) as usize) % chars.len()) as usize;
                        chars[char_idx]
                    } else {
                        mask_char
                    };
                    let col = if treble > 0.8 && (x + y) % 2 == 0 {
                        Color::White
                    } else {
                        Color::Rgb(r, g, b)
                    };
                    spans.push(Span::styled(
                        char_to_draw.to_string(),
                        Style::default().fg(col),
                    ));
                }
            } else {
                let rain_y = ((t * 10.0 + x as f64 * 3.5) % height as f64) as usize;
                if y == rain_y {
                    let char_idx = ((x * 17 + y * 31 + (t * 20.0) as usize) % chars.len()) as usize;
                    spans.push(Span::styled(
                        chars[char_idx].to_string(),
                        Style::default().fg(Color::Rgb(0, 30, 0)),
                    ));
                } else {
                    spans.push(Span::raw(" "));
                }
            }
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), area);
}
