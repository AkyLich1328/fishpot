
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, BorderType, List, ListItem, ListState,
        Padding, Paragraph,
    },
    Frame,
};

use crate::app::{App, Focus, LocalItem, SavedItem};
use crate::config::parse_hex;
use super::truncate_text;

fn lavender() -> Color {
    Color::Rgb(194, 157, 255)
}

fn muted() -> Color {
    Color::Rgb(126, 111, 143)
}

fn selected_style(bg: Color) -> Style {
    Style::default()
        .fg(Color::White)
        .bg(bg)
        .add_modifier(Modifier::BOLD)
}

fn panel_block(
    title: String,
    active: bool,
    app: &App,
) -> Block<'static> {
    let border = if active {
        parse_hex(&app.config.theme.active_border)
    } else {
        parse_hex(&app.config.theme.inactive_border)
    };

    let bg = if app.config.theme.transparent_panels {
        Color::Reset
    } else {
        parse_hex(&app.config.theme.bg_color)
    };

    Block::bordered()
        .title(Span::styled(
            format!(" ◈ {} ", title),
            Style::default()
                .fg(if active { lavender() } else { muted() })
                .add_modifier(Modifier::BOLD),
        ))
        .title_alignment(ratatui::layout::Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border))
        .style(Style::default().bg(bg))
        .padding(Padding::horizontal(1))
}

fn item_style(
    selected: bool,
    playing: bool,
    selected_bg: Color,
    text_color: Color,
) -> Style {
    if selected {
        selected_style(selected_bg)
    } else if playing {
        Style::default()
            .fg(Color::Rgb(130, 255, 180))
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(text_color)
    }
}

fn format_track_name(t: &crate::services::ytdlp::Track) -> String {
    if let Some(a) = &t.artist {
        if !a.is_empty() && a != "Unknown" {
            return format!("{} - {}", a, t.title);
        }
    }

    t.title.clone()
}

pub fn render_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let bg = if app.config.theme.transparent_panels {
        Color::Reset
    } else {
        parse_hex(&app.config.theme.bg_color)
    };

    let accent = parse_hex(&app.config.theme.accent_color);

    let purple = Color::Rgb(191, 0, 255);
    let lavender = Color::Rgb(210, 185, 255);
    let muted = Color::Rgb(105, 90, 125);
    let text = Color::Rgb(225, 220, 240);

    let separator = Style::default().fg(muted);

    let loading_now = app.current.is_some()
        && !app.paused
        && app.duration < 0.5
        && app.time_pos < 0.5;

    let now = if loading_now {
        let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"][app.tick % 10];
        format!("{} загрузка...", spinner)
    } else {
        app.current
            .as_ref()
            .map(format_track_name)
            .unwrap_or_else(|| "Ничего не играет".into())
    };

    let playback = if app.paused {
        ("Ⅱ", Color::Rgb(255, 190, 80))
    } else {
        ("▶", Color::Rgb(100, 255, 160))
    };

    let (repeat, repeat_color) = match app.repeat_mode {
        crate::app::state::RepeatMode::None => {
            ("OFF", muted)
        }
        crate::app::state::RepeatMode::All => {
            ("ALL", purple)
        }
        crate::app::state::RepeatMode::One => {
            ("ONE", Color::Rgb(255, 190, 80))
        }
    };

    let volume_blocks = (app.volume / 10).min(10) as usize;

    let volume_bar = format!(
        "{}{}",
        "▰".repeat(volume_blocks),
        "▱".repeat(10 - volume_blocks)
    );

    let radio = if app.radio_rx.is_some() {
        let spinner = [
            "⠋", "⠙", "⠹", "⠸", "⠼",
            "⠴", "⠦", "⠧", "⠇", "⠏",
        ][app.tick % 10];

        Some((
            format!("{} RADIO", spinner),
            Color::Rgb(255, 100, 220),
        ))
    } else if app.radio_mode {
        Some((
            "◉ RADIO".to_string(),
            Color::Rgb(255, 100, 220),
        ))
    } else {
        None
    };

    let download = match app.download_percent {
        Some(p) if p > 0.0 => {
            Some(format!("↓ {:.0}%", p))
        }
        Some(_) => Some("↓ Загрузка".to_string()),
        None if app.download_rx.is_some() => {
            Some("↓ Загрузка".to_string())
        }
        _ => None,
    };

    let sleep = app.sleep_timer.map(|end| {
        let remaining = end
            .saturating_duration_since(std::time::Instant::now())
            .as_secs();

        if remaining >= 3600 {
            format!("◷ {}ч {}м", remaining / 3600, (remaining % 3600) / 60)
        } else {
            format!("◷ {}м", (remaining + 59) / 60)
        }
    });

    let queue = if app.queue.is_empty() {
        None
    } else {
        Some(format!("♫ {}", app.queue.len()))
    };

    let bold = Modifier::BOLD;
    let accent_style = Style::default()
        .fg(accent)
        .add_modifier(bold);

    let mut spans: Vec<Span> = Vec::new();


    // ============================================================
    // секция громкости
    // ============================================================

    spans.extend([
        Span::styled(" ◖ ", accent_style),
        Span::styled(
            format!("{:>3}%", app.volume),
            Style::default()
                .fg(lavender)
                .add_modifier(bold),
        ),
        Span::styled(" ", Style::default()),
        Span::styled(
            volume_bar,
            Style::default().fg(accent),
        ),
        Span::styled(" ", Style::default()),
        Span::styled("│", separator),
    ]);

    // ============================================================
    // секция повторения
    // ============================================================

    spans.extend([
        Span::styled(" ⟳ ", accent_style),
        Span::styled(
            repeat,
            Style::default()
                .fg(repeat_color)
                .add_modifier(bold),
        ),
        Span::styled("  │", separator),
    ]);

    // ============================================================
    // секция радио
    // ============================================================

    if let Some((label, color)) = radio {
        spans.extend([
            Span::styled(
                format!(" {} ", label),
                Style::default()
                    .fg(color)
                    .add_modifier(bold),
            ),
            Span::styled("│", separator),
        ]);
    }

    // ============================================================
    // секция загрузки
    // ============================================================

    if let Some(download) = download {
        spans.extend([
            Span::styled(
                format!(" {} ", download),
                Style::default()
                    .fg(Color::Rgb(100, 255, 150))
                    .add_modifier(bold),
            ),
            Span::styled("│", separator),
        ]);
    }

    // ============================================================
    // секция спящего режима
    // ============================================================

    if let Some(sleep) = sleep {
        spans.extend([
            Span::styled(
                format!(" {} ", sleep),
                Style::default()
                    .fg(Color::Rgb(100, 190, 255))
                    .add_modifier(bold),
            ),
            Span::styled("│", separator),
        ]);
    }

    // ============================================================
    // queue
    // ============================================================

    if let Some(queue) = queue {
        spans.extend([
            Span::styled(
                format!(" {} ", queue),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(bold),
            ),
            Span::styled("│", separator),
        ]);
    }

    // ============================================================
    // секция статуса
    // ============================================================

    spans.extend([
        Span::styled(
            format!(" {} ", playback.0),
            Style::default()
                .fg(playback.1)
                .add_modifier(bold),
        ),
        Span::styled(
            format!(" {} ", app.status),
            Style::default()
                .fg(lavender),
        ),
        Span::styled("│", separator),
    ]);

    // ============================================================
    // секция воспроизведения
    // ============================================================

    spans.extend([
        Span::styled(
            " ♫ ",
            accent_style,
        ),
        Span::styled(
            format!(" {} ", now),
            Style::default()
                .fg(text)
                .add_modifier(bold),
        ),
    ]);

    let status = Paragraph::new(Line::from(spans))
        .style(Style::default().bg(bg));

    f.render_widget(status, area);
}


// ============================================================
// Окно результата
// ============================================================
pub fn render_results(f: &mut Frame, app: &App, area: Rect) {
    let active = app.focus == Focus::Results;

    let selected_bg = parse_hex(&app.config.theme.selected_bg);
    let text_color = parse_hex(&app.config.theme.text_color);

    let items: Vec<ListItem> = app.results
        .iter()
        .enumerate()
        .map(|(i, track)| {
            let playing = app.current
                .as_ref()
                .map(|c| c.id == track.id)
                .unwrap_or(false);

            let selected = i == app.selected;

            let icon = if playing {
                "▶"
            } else if track.local_path.is_some() {
                "◆"
            } else if track.source.as_deref() == Some("soundcloud") {
                "☁"
            } else {
                "♪"
            };

            let title = format!(
                "{:>3}  {}  {}",
                i + 1,
                icon,
                format_track_name(track)
            );

            let title = truncate_text(
                &title,
                area.width.saturating_sub(5) as usize,
            );

            ListItem::new(title).style(item_style(
                selected,
                playing,
                selected_bg,
                text_color,
            ))
        })
        .collect();

    let title = format!("RESULT");

    let mut state = ListState::default();

    if !items.is_empty() {
        state.select(Some(app.selected));
    }

    f.render_stateful_widget(
        List::new(items)
            .block(panel_block(title, active, app))
            .scroll_padding(3),
        area,
        &mut state,
    );
}

// ============================================================
// Окно рекомендаций
// ============================================================
pub fn render_recommendations(f: &mut Frame,app: &App,area: Rect) {
    let active = app.focus == Focus::Recommendations;

    let selected_bg = parse_hex(&app.config.theme.selected_bg);
    let text_color = parse_hex(&app.config.theme.text_color);

    let items: Vec<ListItem> = app.recommendations.items
        .iter()
        .enumerate()
        .map(|(i, rec)| {
            let playing = app.current
                .as_ref()
                .map(|c| c.id == rec.track.id)
                .unwrap_or(false);

            let selected = i == app.recommendations.selected;

            let icon = if playing { "▶" } else { "✦" };

            let hits = if rec.hits > 1 {
                format!("  ×{}", rec.hits)
            } else {
                String::new()
            };

            let text = format!(
                "{:>3}  {}  {}{}",
                i + 1,
                icon,
                format_track_name(&rec.track),
                hits
            );

            let text = truncate_text(
                &text,
                area.width.saturating_sub(5) as usize,
            );

            ListItem::new(text).style(item_style(
                selected,
                playing,
                selected_bg,
                text_color,
            ))
        })
        .collect();

    let mode_tag = app.recommendations.mode.label();
    let title = if app.recommendations.loading {
        format!("RECOMMENDATIONS [{}] · LOADING", mode_tag)
    } else if !app.recommendations.genre_counts.is_empty() {
        let top: Vec<String> = app.recommendations.genre_counts
            .iter()
            .take(2)
            .map(|(g, c)| format!("{}:{}", g, c))
            .collect();
        format!("RECOMMENDATIONS [{}] · {}", mode_tag, top.join(" · "))
    } else {
        format!("RECOMMENDATIONS [{}] · y → source", mode_tag)
    };

    let mut state = ListState::default();

    if !items.is_empty() {
        state.select(Some(app.recommendations.selected));
    }

    f.render_stateful_widget(
        List::new(items)
            .block(panel_block(title, active, app))
            .scroll_padding(3),
        area,
        &mut state,
    );
}

// ============================================================
// Окно локальных файлов
// ============================================================
pub fn render_local(f: &mut Frame, app: &App, area: Rect) {
    let active = app.focus == Focus::Local;

    let selected_bg = parse_hex(&app.config.theme.selected_bg);

    let items: Vec<ListItem> = app.local_items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let (mut text, color, is_playing) = match item {
                LocalItem::Dir(path) => (
                    format!("▸  {}", path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()),
                    Color::Cyan,
                    false,
                ),

                LocalItem::File(track) => {
                    let playing = app.current
                        .as_ref()
                        .map(|c| c.id == track.id)
                        .unwrap_or(false);

                    (
                        format!(
                            "{}  {}",
                            if playing { "▶" } else { "♫" },
                            track.title
                        ),
                        Color::White,
                        playing,
                    )
                }
            };

            text = truncate_text(
                &text,
                area.width.saturating_sub(5) as usize,
            );

            ListItem::new(text).style(item_style(
                i == app.local_selected,
                is_playing,
                selected_bg,
                color,
            ))
        })
        .collect();

    let path = app.current_dir
        .strip_prefix(std::env::var("HOME").unwrap_or_default())
        .map(|p| format!("~/{}", p.display()))
        .unwrap_or_else(|_| app.current_dir.to_string_lossy().to_string());

    let short = if path.chars().count() > 28 {
        let chars: Vec<char> = path.chars().collect();

        format!(
            "…{}",
            chars[chars.len() - 27..].iter().collect::<String>()
        )
    } else {
        path
    };

    let title = format!("·{}", short);

    let mut state = ListState::default();

    if !items.is_empty() {
        state.select(Some(app.local_selected));
    }

    f.render_stateful_widget(
        List::new(items)
            .block(panel_block(title, active, app))
            .scroll_padding(3),
        area,
        &mut state,
    );
}

// ============================================================
// Окно сохраненных треков
// ============================================================
pub fn render_saved(f: &mut Frame, app: &App, area: Rect) {
    let active = app.focus == Focus::Saved;

    let selected_bg = parse_hex(&app.config.theme.selected_bg);

    let items = app.get_saved_items();

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let (mut text, color, playing) = match item {
                SavedItem::Folder { name, .. } => (
                    format!("▸  {}", name),
                    Color::Cyan,
                    false,
                ),

                SavedItem::Track { track, .. } => {
                    let playing = app.current
                        .as_ref()
                        .map(|c| c.id == track.id)
                        .unwrap_or(false);

                    (
                        format!(
                            "{}  {}",
                            if playing { "▶" } else { "♫" },
                            format_track_name(track)
                        ),
                        Color::White,
                        playing,
                    )
                }
            };

            text = truncate_text(
                &text,
                area.width.saturating_sub(5) as usize,
            );

            ListItem::new(text).style(item_style(
                i == app.saved_selected,
                playing,
                selected_bg,
                color,
            ))
        })
        .collect();

    // Current bookmark folder
    let mut current = &app.saved_tree;
    let mut names = Vec::new();

    for &i in &app.saved_path {
        names.push(current.folders[i].name.clone());
        current = &current.folders[i];
    }

    let path = names.join(" / ");

    let title = if path.is_empty() { format!("BOOKMARKS",) } 
    else { format!("BOOKMARKS · {}",path) };

    let mut state = ListState::default();

    if !list_items.is_empty() { state.select(Some(app.saved_selected)); }

    f.render_stateful_widget(
        List::new(list_items)
            .block(panel_block(title, active, app))
            .scroll_padding(3),
        area,
        &mut state,
    );
}
