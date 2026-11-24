pub mod components;
pub mod popups;
pub mod visualizer;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, BorderType, Padding, Paragraph},
    Frame,
};

use crate::app::{App, Mode};
use crate::config::parse_hex;


pub fn draw(f: &mut Frame, app: &mut App) {
    use ratatui::widgets::Gauge;

    let bg = if app.config.theme.transparent_panels {
        Color::Reset
    } else {
        parse_hex(&app.config.theme.bg_color)
    };

    let accent = parse_hex(&app.config.theme.accent_color);
    let inactive = parse_hex(&app.config.theme.inactive_border);
    let text_color = parse_hex(&app.config.theme.text_color);

    f.render_widget(
        Block::default().style(Style::default().bg(bg)),
        f.area(),
    );

    // полноэкранный визуализатор
    if app.fullscreen_viz {
        let chunks = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(1),
        ]).split(f.area());

        visualizer::render_visualizer(f, app, chunks[0]);
        components::render_status_bar(f, app, chunks[1]);

        // Ambient поверх визуализатора
        if app.ambient_effect {
            visualizer::render_ambient_effect(f, app, chunks[0]);
        }

        // Все модальные окна должны рисоваться и во fullscreen
        if app.queue_window_open { popups::render_queue(f, app); }
        if app.show_help { popups::render_help(f, app); }
        if app.show_lyrics { popups::render_lyrics(f, app); }
        if app.confirm_delete.is_some()
            || app.confirm_delete_bookmark.is_some()
        {
            popups::render_confirm_delete(f, app);
        }
        if app.stats_window_open { popups::render_stats(f, app); }
        if app.picker.open { popups::render_folder_picker(f, app); }
        return;
    }

    
    let chunks = Layout::vertical([
        Constraint::Length(1), // Header
        Constraint::Length(3), // Search
        Constraint::Min(6),    // Workspace
        Constraint::Length(3), // Progress
        Constraint::Length(1), // Status
    ]).split(f.area());

    let header = Paragraph::new(
        ratatui::text::Line::from(vec![
            ratatui::text::Span::styled(
                " ◈ FISHPOT ",
                Style::default()
                    .fg(accent)
                    .add_modifier(ratatui::style::Modifier::BOLD),
            ),
            ratatui::text::Span::styled(
                "                                      ",
                Style::default(),
            ),
            ratatui::text::Span::styled(
                " [ ? ] HELP ",
                Style::default().fg(inactive),
            ),
            ratatui::text::Span::styled(
                " [ S ] STATS ",
                Style::default().fg(inactive),
            ),
        ])
    );

    f.render_widget(header, chunks[0]);

    // ─────────────────────────────
    // поиск
    // ─────────────────────────────

    let spinner = [
        "⠋", "⠙", "⠹", "⠸", "⠼",
        "⠴", "⠦", "⠧", "⠇", "⠏",
    ][app.tick % 10];

    let (title, title_style) = match app.mode {
        Mode::Searching => (
            format!(" {} SEARCH [{}] · Tab: switch ", spinner, app.search_source.label()),
            Style::default().fg(accent),
        ),
        Mode::Seeking => (
            format!(" {} SEEK ", spinner),
            Style::default().fg(Color::Cyan),
        ),
        Mode::Importing => (
            format!(" {} IMPORT PLAYLIST ", spinner),
            Style::default().fg(Color::Yellow),
        ),
        Mode::CreatingDir => (
            format!(" {} NEW FOLDER ", spinner),
            Style::default().fg(Color::Green),
        ),
        Mode::FilteringLocal => (
            format!(" {} FILTER LIBRARY ", spinner),
            Style::default().fg(Color::Cyan),
        ),
        Mode::RenamingFile => (
            format!(" {} RENAME FILE ", spinner),
            Style::default().fg(Color::Green),
        ),
        Mode::CreatingBookmarkFolder => (
            format!(" {} NEW BOOKMARK FOLDER ", spinner),
            Style::default().fg(Color::Green),
        ),
        Mode::RenamingBookmarkFolder => (
            format!(" {} RENAME BOOKMARK FOLDER ", spinner),
            Style::default().fg(Color::Green),
        ),
        Mode::RenamingBookmarkTrack => (
            format!(" {} RENAME BOOKMARK TRACK ", spinner),
            Style::default().fg(Color::Green),
        ),
        Mode::SleepTimer => (
            format!(" {} SLEEP TIMER ", spinner),
            Style::default().fg(Color::Cyan),
        ),
        Mode::Normal => (
            "· Press / to search YouTube.".to_string(),
            Style::default().fg(text_color),
        ),
    };

    let display_text = match app.mode {
        Mode::FilteringLocal => &app.local_filter,
        _ => &app.input,
    };

    let search_block = Block::bordered()
        .title(title)
        .title_alignment(ratatui::layout::Alignment::Left)
        .border_type(BorderType::Rounded)
        .border_style(title_style)
        .style(Style::default().bg(bg))
        .padding(Padding::horizontal(2));

    f.render_widget(
        Paragraph::new(display_text.as_str())
            .style(Style::default().fg(Color::White))
            .block(search_block),
        chunks[1],
    );

    //основа

    let weights = &app.config.panel_weights;

    let left_weight = (
        if app.show_local { weights[0] as u32 } else { 0 }
    ) + (
        if app.show_saved { weights[2] as u32 } else { 0 }
    );

    let center_weight = (
        if app.show_results { weights[1] as u32 } else { 0 }
    ) + (
        if app.show_recommendations { weights[3] as u32 } else { 0 }
    );

    let viz_weight = (left_weight + center_weight).max(1);
    let total_weight = left_weight + center_weight + viz_weight;

    let workspace = Layout::horizontal([
        Constraint::Ratio(left_weight, total_weight),
        Constraint::Ratio(center_weight, total_weight),
        Constraint::Ratio(viz_weight, total_weight),
    ])
    .split(chunks[2]);

    // левая часть
    if app.show_local && app.show_saved {
        let total = (weights[0] as u32 + weights[2] as u32).max(1);

        let left = Layout::vertical([
            Constraint::Ratio(weights[0] as u32, total),
            Constraint::Ratio(weights[2] as u32, total),
        ])
        .split(workspace[0]);

        app.layout_rects[0] = left[0];
        app.layout_rects[2] = left[1];

        components::render_local(f, app, left[0]);
        components::render_saved(f, app, left[1]);

    } else if app.show_local {
        app.layout_rects[0] = workspace[0];
        app.layout_rects[2] = Rect::default();

        components::render_local(f, app, workspace[0]);

    } else if app.show_saved {
        app.layout_rects[0] = Rect::default();
        app.layout_rects[2] = workspace[0];

        components::render_saved(f, app, workspace[0]);

    } else {
        app.layout_rects[0] = Rect::default();
        app.layout_rects[2] = Rect::default();
    }

    // центр
    if app.show_results && app.show_recommendations {
        let total = (weights[1] as u32 + weights[3] as u32).max(1);

        let center = Layout::vertical([
            Constraint::Ratio(weights[1] as u32, total),
            Constraint::Ratio(weights[3] as u32, total),
        ])
        .split(workspace[1]);

        app.layout_rects[1] = center[0];
        app.layout_rects[3] = center[1];

        components::render_results(f, app, center[0]);
        components::render_recommendations(f, app, center[1]);

    } else if app.show_results {
        app.layout_rects[1] = workspace[1];
        app.layout_rects[3] = Rect::default();

        components::render_results(f, app, workspace[1]);

    } else if app.show_recommendations {
        app.layout_rects[1] = Rect::default();
        app.layout_rects[3] = workspace[1];

        components::render_recommendations(f, app, workspace[1]);

    } else {
        app.layout_rects[1] = Rect::default();
        app.layout_rects[3] = Rect::default();
    }

    // правая часть
    app.layout_rects[4] = workspace[2];

    visualizer::render_visualizer(
        f,
        app,
        workspace[2],
    );

    if app.ambient_effect {
        visualizer::render_ambient_effect(
            f,
            app,
            workspace[2],
        );
    }


    //прогресс бар
    let current = app.time_pos.max(0.0);
    let duration = app.duration.max(0.0);

    let time_str = format!(
        "  {:02}:{:02}  /  {:02}:{:02}  ",
        (current / 60.0) as u64,
        (current % 60.0) as u64,
        (duration / 60.0) as u64,
        (duration % 60.0) as u64,
    );

    let ratio = if duration > 0.0 {
        (current / duration).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let progress = Gauge::default()
        .block(
            Block::bordered()
                .title(time_str)
                .title_alignment(ratatui::layout::Alignment::Center)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(inactive)),
        )
        .gauge_style(
            Style::default()
                .fg(accent)
                .bg(bg),
        )
        .ratio(ratio);

    f.render_widget(progress, chunks[3]);

    // статус бар

    components::render_status_bar(
        f,
        app,
        chunks[4],
    );

    //всякие попупы))

    if app.recommendations.source_picker_open { popups::render_recommendation_picker(f, app); }

    if app.queue_window_open { popups::render_queue(f, app); }

    if app.show_help { popups::render_help(f, app); }

    if app.show_lyrics { popups::render_lyrics(f, app); }

    if app.confirm_delete.is_some()
        || app.confirm_delete_bookmark.is_some() { popups::render_confirm_delete(f, app); }

    if app.stats_window_open { popups::render_stats(f, app); }

    if app.picker.open { popups::render_folder_picker(f, app); }
}

pub fn centered_rect(px: u16, py: u16, r: Rect) -> Rect {
    let v = Layout::vertical([Constraint::Percentage((100 - py) / 2), Constraint::Percentage(py), Constraint::Percentage((100 - py) / 2)]).split(r);
    Layout::horizontal([Constraint::Percentage((100 - px) / 2), Constraint::Percentage(px), Constraint::Percentage((100 - px) / 2)]).split(v[1])[1]
}

pub fn truncate_text(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars < 4 {
        return "...".chars().take(max_chars).collect();
    }
    let take = max_chars.saturating_sub(3);
    format!("{}...", text.chars().take(take).collect::<String>())
}