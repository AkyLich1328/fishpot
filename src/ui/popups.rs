use ratatui::{layout::{Constraint, Layout,Alignment}, style::{Color, Modifier, Style}, 
text::{Line, Span}, widgets::{Block, BorderType, Clear, Padding,Borders,Wrap, Paragraph,List,ListItem,ListState}, Frame};
use crate::app::{App, SavedItem};
use crate::config::parse_hex;
use super::{centered_rect, truncate_text};
use crate::app::state::TranslationLang;


pub fn render_lyrics(f: &mut Frame, app: &App) {
    use ratatui::layout::Alignment;
    let accent = parse_hex(&app.config.theme.accent_color);

    let bg = Color::Rgb(13, 10, 19);
    let text = Color::Rgb(225, 215, 240);
    let muted = Color::Rgb(115, 105, 135);
    let separator = Color::Rgb(60, 42, 78);

    let area = super::centered_rect(68, 82, f.area());

    f.render_widget(Clear, area);

    let lang_name = match app.translation.lang {
        TranslationLang::Original => "ORIGINAL",
        TranslationLang::Russian => "РУССКИЙ",
        TranslationLang::Ukrainian => "УКРАЇНСЬКА",
        TranslationLang::English => "ENGLISH",
    };

    let block = Block::bordered()
        .title(Line::from(vec![
            Span::styled(
                " ◆ ",
                Style::default().fg(accent),
            ),
            Span::styled(
                "LYRICS",
                Style::default()
                    .fg(accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "  ◈  ",
                Style::default().fg(separator),
            ),
            Span::styled(
                lang_name,
                Style::default().fg(text),
            ),
            Span::styled(
                " ◆ ",
                Style::default().fg(accent),
            ),
        ]))
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent))
        .style(Style::default().bg(bg))
        .padding(Padding {
            left: 2,
            right: 2,
            top: 1,
            bottom: 1,
        });

    let inner = block.inner(area);

    f.render_widget(block, area);

    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
        Constraint::Length(2),
    ])
    .split(inner);

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "♫ ",
            Style::default().fg(accent),
        ),
        Span::styled(
            "SING ALONG",
            Style::default()
                .fg(text)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "     │     ",
            Style::default().fg(separator),
        ),
        Span::styled(
            "1 RU",
            Style::default().fg(accent),
        ),
        Span::styled("  ", Style::default()),
        Span::styled(
            "2 UA",
            Style::default().fg(accent),
        ),
        Span::styled("  ", Style::default()),
        Span::styled(
            "3 EN",
            Style::default().fg(accent),
        ),
        Span::styled("  ", Style::default()),
        Span::styled(
            "4 ORIG",
            Style::default().fg(accent),
        ),
    ]))
    .alignment(Alignment::Center)
    .style(Style::default().bg(bg));

    f.render_widget(header, chunks[0]);

    let line = Paragraph::new(
        "─".repeat(chunks[1].width as usize),
    )
    .style(Style::default().fg(separator).bg(bg));

    f.render_widget(line, chunks[1]);

    if app.translation.loading {
        let loading = Paragraph::new(vec![
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "◈",
                    Style::default()
                        .fg(accent)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "TRANSLATING LYRICS...",
                    Style::default()
                        .fg(accent)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    "Пожалуйста, подождите",
                    Style::default().fg(muted),
                ),
            ]),
        ])
        .alignment(Alignment::Center)
        .style(Style::default().bg(bg));

        f.render_widget(loading, chunks[2]);

        let footer = Paragraph::new(
            " ◈ Processing translation "
        )
        .style(Style::default().fg(muted).bg(bg))
        .alignment(Alignment::Center);

        f.render_widget(footer, chunks[4]);

        return;
    }

    let display_lyrics =
        if let Some(translated) = &app.translation.translated {
            translated
        } else if let Some(original) = &app.lyrics_data {
            original
        } else {
            let empty = Paragraph::new(vec![
                Line::from(""),
                Line::from(vec![
                    Span::styled(
                        "♫",
                        Style::default()
                            .fg(accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::styled(
                        "LYRICS NOT FOUND",
                        Style::default()
                            .fg(text)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(vec![
                    Span::styled(
                        "Текст этой песни пока недоступен",
                        Style::default().fg(muted),
                    ),
                ]),
            ])
            .alignment(Alignment::Center)
            .style(Style::default().bg(bg));

            f.render_widget(empty, chunks[2]);

            let footer = Paragraph::new(
                " Esc Close "
            )
            .style(Style::default().fg(muted).bg(bg))
            .alignment(Alignment::Center);

            f.render_widget(footer, chunks[4]);

            return;
        };

    let mut current_idx = 0;

    for (i, (time, _)) in display_lyrics.iter().enumerate() {
        if *time >= 0.0 && *time <= app.time_pos + 0.15 {
            current_idx = i;
        } else if *time > app.time_pos + 0.15 {
            break;
        }
    }

    let mut lines: Vec<Line> = Vec::new();
    let mut active_display_idx: Option<usize> = None;

    for (i, (time, lyric)) in display_lyrics.iter().enumerate() {
        if lyric.trim().is_empty() {
            continue;
        }

        if i == current_idx && *time >= 0.0 {
            active_display_idx = Some(lines.len());

            lines.push(Line::from(vec![
                Span::styled(
                    " ◆ ",
                    Style::default()
                        .fg(accent)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    lyric.as_str(),
                    Style::default()
                        .fg(accent)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled(
                    "   ",
                    Style::default(),
                ),
                Span::styled(
                    lyric.as_str(),
                    Style::default().fg(text),
                ),
            ]));
        }
    }

    if lines.is_empty() {
        let empty = Paragraph::new(
            "Текст песни пуст"
        )
        .alignment(Alignment::Center)
        .style(
            Style::default()
                .fg(muted)
                .bg(bg),
        );

        f.render_widget(empty, chunks[2]);
        return;
    }

    let scroll = if let Some(s) = app.lyrics_scroll {
        s
    } else {
        active_display_idx
            .unwrap_or(0)
            .saturating_sub(chunks[2].height as usize / 2)
            as u16
    };

    let lyrics = Paragraph::new(lines)
        .scroll((scroll, 0))
        .alignment(Alignment::Center)
        .style(Style::default().bg(bg));

    f.render_widget(lyrics, chunks[2]);

    let bottom_line = Paragraph::new(
        "─".repeat(chunks[3].width as usize),
    )
    .style(Style::default().fg(separator).bg(bg));

    f.render_widget(bottom_line, chunks[3]);

    let key_style = Style::default()
        .fg(accent)
        .add_modifier(Modifier::BOLD);

    let label_style = Style::default().fg(muted);

    let footer = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(" 1 ", key_style),
            Span::styled("RU", label_style),

            Span::raw("   "),

            Span::styled(" 2 ", key_style),
            Span::styled("UA", label_style),

            Span::raw("   "),

            Span::styled(" 3 ", key_style),
            Span::styled("EN", label_style),

            Span::raw("   "),

            Span::styled(" 4 ", key_style),
            Span::styled("ORIG", label_style),

            Span::raw("   │   "),

            Span::styled(" ↑↓ ", key_style),
            Span::styled("Scroll", label_style),

            Span::raw("   "),

            Span::styled(" ESC ", key_style),
            Span::styled("Close", label_style),
        ]),
        Line::from(vec![
            Span::styled(
                "◆ ",
                Style::default().fg(accent),
            ),
            Span::styled(
                "FOLLOW THE MUSIC",
                Style::default()
                    .fg(muted)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]),
    ])
    .alignment(Alignment::Center)
    .style(Style::default().bg(bg));

    f.render_widget(footer, chunks[4]);
}

pub fn render_help(f: &mut Frame, app: &App) {
    let accent = parse_hex(&app.config.theme.accent_color);
    let active = parse_hex(&app.config.theme.active_border);

    // Почти на весь экран — нужно место для полных описаний
    let area = centered_rect(95, 98, f.area());
    f.render_widget(Clear, area);

    let bg = Color::Rgb(15, 13, 21);
    let panel = Color::Rgb(23, 19, 32);
    let muted = Color::Rgb(155, 143, 173);
    let key_bg = Color::Rgb(43, 30, 61);

    let outer = Block::default()
        .title(" ◈ HELP CENTER ")
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent))
        .style(Style::default().bg(bg))
        .padding(Padding::uniform(1));

    let inner = outer.inner(area);
    f.render_widget(outer, area);

    let chunks = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .split(inner);

    // 3 колонки
    let columns = Layout::horizontal([
        Constraint::Percentage(33),
        Constraint::Length(1),
        Constraint::Percentage(33),
        Constraint::Length(1),
        Constraint::Percentage(33),
    ])
    .split(chunks[1]);

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "  KEYBOARD SHORTCUTS",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled("  /  ", Style::default().fg(muted)),
        Span::styled("УПРАВЛЕНИЕ ПЛЕЕРОМ", Style::default().fg(muted)),
    ]))
    .alignment(Alignment::Center);

    f.render_widget(header, chunks[0]);

    let key_style = Style::default()
        .fg(active)
        .bg(key_bg)
        .add_modifier(Modifier::BOLD);

    let desc_style = Style::default().fg(Color::Rgb(220, 211, 230));

    let title_style = Style::default().fg(accent).add_modifier(Modifier::BOLD);

    let section = |name: &str| -> Line<'static> {
        Line::from(vec![
            Span::styled(" ━ ", Style::default().fg(accent)),
            Span::styled(name.to_string(), title_style),
        ])
    };

    // Полные описания, ключ 10 символов
    let entry = |key: &str, description: &str| -> Line<'static> {
        Line::from(vec![
            Span::styled(format!(" {:<10} ", key), key_style),
            Span::styled(description.to_string(), desc_style),
        ])
    };

    // ====== КОЛОНКА 1: НАВИГАЦИЯ + ВОСПРОИЗВЕДЕНИЕ =====
    let mut col1 = Vec::<Line>::new();

    col1.push(section("НАВИГАЦИЯ"));
    col1.push(entry("Tab", "Сменить фокус"));
    col1.push(entry("1/2/3/4", "Переключение панелей"));
    col1.push(entry("j/k ↑/↓", "Листать список"));
    col1.push(entry("Enter", "Играть / Открыть папку"));
    col1.push(entry("Backspace", "На уровень выше"));
    col1.push(entry("[ / ]", "Изменить размер окон"));
    col1.push(entry("M", "Переместить файлы"));

    col1.push(Line::from(""));
    col1.push(section("ВОСПРОИЗВЕДЕНИЕ"));
    col1.push(entry("Space", "Пауза / Продолжить"));
    col1.push(entry("h/l ←/→", "Перемотка -5/+5 сек"));
    col1.push(entry("s", "Перейти к времени mm:ss"));
    col1.push(entry("+/-", "Громкость"));
    col1.push(entry("n", "Следующий трек"));
    col1.push(entry("r", "Shuffle"));
    col1.push(entry("R", "Режим повтора"));
    col1.push(entry("I", "Бесконечное радио"));
    col1.push(entry("g", "Генерация радио"));
    col1.push(entry("z", "Добавить в очередь"));
    col1.push(entry("t", "Спящий режим"));

    //====== КОЛОНКА 2: ПОИСК + ФАЙЛЫ + ЗАКЛАДКИ =====
    let mut col2 = Vec::<Line>::new();

    col2.push(section("ПОИСК И ЗАГРУЗКИ"));
    col2.push(entry("/", "Поиск YouTube"));
    col2.push(entry("i", "Скачать плейлист"));
    col2.push(entry("D", "Скачать MP3"));

    col2.push(Line::from(""));
    col2.push(section("ЛОКАЛЬНАЯ БИБЛИОТЕКА"));
    col2.push(entry("m", "Создать папку"));
    col2.push(entry("f", "Фильтр файлов"));
    col2.push(entry("r", "Переименовать файл"));
    col2.push(entry("d", "Удалить файл / папку"));
    col2.push(entry("F5", "Обновить список"));

    col2.push(Line::from(""));
    col2.push(section("ЗАКЛАДКИ И РЕКОМЕНД."));
    col2.push(entry("4", "Открыть рекомендации"));
    col2.push(entry("y", "Источник рекомендаций"));
    col2.push(entry("a", "Умное добавление"));
    col2.push(entry("", "Выделенного / играющего"));
    col2.push(entry("r", "Обновить / Переименовать"));
    col2.push(entry("d", "Удалить закладку"));
    col2.push(entry("x", "Чёрный список"));
    col2.push(entry("m", "Создать папку"));

    // ====== КОЛОНКА 3: ОЧЕРЕДЬ + ЭФФЕКТЫ + СТАТИСТИКА ====
    let mut col3 = Vec::<Line>::new();

    col3.push(section("ОЧЕРЕДЬ ВОСПРОИЗВЕДЕНИЯ"));
    col3.push(entry("e", "Открыть очередь"));
    col3.push(entry("z", "Добавить / Убрать трек"));
    col3.push(entry("Z", "Добавить следующим"));
    col3.push(entry("↑↓ K/J", "Выбор / Переместить"));
    col3.push(entry("Enter", "Воспроизвести выбранный"));
    col3.push(entry("Delete", "Удалить из очереди"));
    col3.push(entry("C", "Очистить очередь"));
    col3.push(entry("Esc", "Закрыть очередь"));

    col3.push(Line::from(""));
    col3.push(section("ЭФФЕКТЫ И ВИЗУАЛ."));
    col3.push(entry("V", "Сменить визуализатор"));
    col3.push(entry("F", "Полный экран"));
    col3.push(entry("T", "Текст песни / Караоке"));

    col3.push(Line::from(""));
    col3.push(section("СТАТИСТИКА"));
    col3.push(entry("S", "Открыть статистику"));


    let panel_block = || {
        Block::default()
            .style(Style::default().bg(panel))
            .padding(Padding::horizontal(1))
    };

    let sep_style = Style::default().fg(Color::Rgb(75, 53, 100));

    f.render_widget(
        Paragraph::new(col1)
            .block(panel_block())
            .wrap(Wrap { trim: false }),
        columns[0],
    );
    f.render_widget(Paragraph::new("│").style(sep_style), columns[1]);
    f.render_widget(
        Paragraph::new(col2)
            .block(panel_block())
            .wrap(Wrap { trim: false }),
        columns[2],
    );
    f.render_widget(Paragraph::new("│").style(sep_style), columns[3]);
    f.render_widget(
        Paragraph::new(col3)
            .block(panel_block())
            .wrap(Wrap { trim: false }),
        columns[4],
    );

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" ESC ", key_style),
        Span::styled(" или любая клавиша ", Style::default().fg(muted)),
        Span::styled("•", Style::default().fg(accent)),
        Span::styled(
            " ЗАКРЫТЬ СПРАВКУ ",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ),
    ]))
    .alignment(Alignment::Center);

    f.render_widget(footer, chunks[2]);
}

pub fn render_confirm_delete(f: &mut Frame, app: &App) {
    let area = centered_rect(50, 20, f.area());
    f.render_widget(Clear, area);
    let accent_color = parse_hex(&app.config.theme.accent_color);

    let block = Block::bordered()
        .title(" Подтверждение ")
        .title_alignment(ratatui::layout::Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent_color))
        .style(Style::default().bg(Color::Rgb(15, 15, 20)));

    let msg = if app.confirm_delete.is_some() {
        "Вы уверены, что хотите удалить файл/папку с диска?"
    } else if let Some(item) = &app.confirm_delete_bookmark {
        match item {
            SavedItem::Folder { name, .. } => {
                return f.render_widget(
                    Paragraph::new(vec![
                        Line::from(format!("Удалить папку '{}'", name)),
                        Line::from("и все вложенные в неё треки?"),
                        Line::from(""),
                        Line::from(Span::styled(
                            "y - Да  |  n/Esc - Нет",
                            Style::default().fg(Color::Yellow),
                        )),
                    ])
                    .block(block)
                    .alignment(ratatui::layout::Alignment::Center),
                    area,
                );
            }
            SavedItem::Track { track, .. } => {
                return f.render_widget(
                    Paragraph::new(vec![
                        Line::from("Удалить трек из закладок?"),
                        Line::from(""),
                        Line::from(Span::styled(&track.title, Style::default().fg(Color::Cyan))),
                        Line::from(""),
                        Line::from(Span::styled(
                            "y - Да  |  n/Esc - Нет",
                            Style::default().fg(Color::Yellow),
                        )),
                    ])
                    .block(block)
                    .alignment(ratatui::layout::Alignment::Center),
                    area,
                );
            }
        }
    } else {
        "?"
    };

    let text = vec![
        Line::from(msg),
        Line::from(""),
        Line::from(Span::styled(
            "y - Да  |  n/Esc - Нет",
            Style::default().fg(Color::Yellow),
        )),
    ];
    f.render_widget(
        Paragraph::new(text)
            .block(block)
            .alignment(ratatui::layout::Alignment::Center),
        area,
    );
}

pub fn render_stats(f: &mut Frame, app: &App) {
    use std::collections::HashMap;

    let accent = parse_hex(&app.config.theme.accent_color);

    let bg = Color::Rgb(15, 13, 21);
    let panel = Color::Rgb(24, 19, 33);
    let muted = Color::Rgb(139, 124, 158);
    let white = Color::Rgb(230, 220, 240);
    let purple = Color::Rgb(190, 110, 255);
    let dark_purple = Color::Rgb(75, 45, 105);

    let area = centered_rect(85, 82, f.area());
    f.render_widget(Clear, area);

    let outer = Block::default()
        .title(" ◈ MUSIC ANALYTICS ")
        .title_alignment(ratatui::layout::Alignment::Center)
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent))
        .style(Style::default().bg(bg))
        .padding(Padding::uniform(1));

    let inner = outer.inner(area);
    f.render_widget(outer, area);

    // Основная статистика
    let total_plays = app.history.len();

    let unique_tracks = app.history
        .iter()
        .map(|t| &t.id)
        .collect::<std::collections::HashSet<_>>()
        .len();

    let diversity = if total_plays > 0 {
        unique_tracks * 100 / total_plays
    } else {
        0
    };

    let format_title = |track: &crate::services::ytdlp::Track| -> String {
        match &track.artist {
            Some(a) if !a.is_empty() && a != "Unknown" => {
                format!("{} - {}", a, track.title)
            }
            _ => track.title.clone(),
        }
    };

    // Подсчёт популярности
    let mut play_counts: HashMap<String, (usize, &crate::services::ytdlp::Track)> =
        HashMap::new();

    for track in &app.history {
        let entry = play_counts
            .entry(track.id.clone())
            .or_insert((0, track));

        entry.0 += 1;
    }

    let mut top_tracks: Vec<_> = play_counts.into_values().collect();

    top_tracks.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.title.cmp(&b.1.title))
    });

    let max_count = top_tracks
        .first()
        .map(|t| t.0)
        .unwrap_or(1);

    // Разметка
    let layout = ratatui::layout::Layout::vertical([
        ratatui::layout::Constraint::Length(5),
        ratatui::layout::Constraint::Min(10),
        ratatui::layout::Constraint::Length(1),
    ])
    .split(inner);

    let cards = ratatui::layout::Layout::horizontal([
        ratatui::layout::Constraint::Percentage(34),
        ratatui::layout::Constraint::Percentage(33),
        ratatui::layout::Constraint::Percentage(33),
    ])
    .split(layout[0]);

    let card_style = Style::default().bg(panel);

    let render_card = |f: &mut Frame,
                       area: ratatui::layout::Rect,
                       title: &str,
                       value: String,
                       subtitle: &str| {
        let content = vec![
            Line::from(Span::styled(
                format!(" {}", title),
                Style::default().fg(muted),
            )),
            Line::from(Span::styled(
                format!(" {}", value),
                Style::default()
                    .fg(purple)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!(" {}", subtitle),
                Style::default().fg(muted),
            )),
        ];

        let block = Block::default()
            .borders(ratatui::widgets::Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(dark_purple))
            .style(card_style);

        f.render_widget(
            Paragraph::new(content).block(block),
            area,
        );
    };

    render_card(
        f,
        cards[0],
        "TOTAL PLAYS",
        total_plays.to_string(),
        "Всего прослушиваний",
    );

    render_card(
        f,
        cards[1],
        "UNIQUE TRACKS",
        unique_tracks.to_string(),
        "Уникальных композиций",
    );

    render_card(
        f,
        cards[2],
        "DIVERSITY",
        format!("{}%", diversity),
        "Разнообразие библиотеки",
    );

    let columns = ratatui::layout::Layout::horizontal([
        ratatui::layout::Constraint::Percentage(48),
        ratatui::layout::Constraint::Percentage(52),
    ])
    .split(layout[1]);

    let top_block = Block::default()
        .title(" ◈ TOP 5 TRACKS ")
        .title_style(
            Style::default()
                .fg(accent)
                .add_modifier(Modifier::BOLD),
        )
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(dark_purple))
        .style(card_style)
        .padding(Padding::uniform(1));

    let top_inner = top_block.inner(columns[0]);

    let mut top_lines = Vec::new();

    if top_tracks.is_empty() {
        top_lines.push(Line::from(""));
        top_lines.push(Line::from(Span::styled(
            "   Пока нет данных",
            Style::default().fg(muted),
        )));
        top_lines.push(Line::from(Span::styled(
            "   Включите музыку!",
            Style::default().fg(purple),
        )));
    } else {
        top_lines.push(Line::from(Span::styled(
            "  САМЫЕ ПОПУЛЯРНЫЕ",
            Style::default()
                .fg(muted)
                .add_modifier(Modifier::BOLD),
        )));

        top_lines.push(Line::from(""));

        for (i, (count, track)) in top_tracks.iter().take(5).enumerate() {
            let title = format_title(track);

            let max_title_width =
                (top_inner.width as usize).saturating_sub(19);

            let display_title = truncate_text(&title, max_title_width);

            let bar_width = ((*count * 10) / max_count).max(1).min(10);

            let bar = "▰".repeat(bar_width);
            let empty_bar = "▱".repeat(10 - bar_width);

            let rank_style = if i == 0 {
                Style::default()
                    .fg(purple)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(muted)
            };

            top_lines.push(Line::from(vec![
                Span::styled(
                    format!(" {:02} ", i + 1),
                    rank_style,
                ),
                Span::styled(
                    display_title,
                    Style::default().fg(white),
                ),
            ]));

            top_lines.push(Line::from(vec![
                Span::raw("    "),
                Span::styled(
                    bar,
                    Style::default().fg(accent),
                ),
                Span::styled(
                    empty_bar,
                    Style::default().fg(dark_purple),
                ),
                Span::styled(
                    format!(" {}x", count),
                    Style::default()
                        .fg(purple)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));

            top_lines.push(Line::from(""));
        }
    }

    f.render_widget(
        Paragraph::new(top_lines).block(top_block),
        columns[0],
    );

    let recent_block = Block::default()
        .title(" ◷ RECENTLY PLAYED ")
        .title_style(
            Style::default()
                .fg(accent)
                .add_modifier(Modifier::BOLD),
        )
        .borders(ratatui::widgets::Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(dark_purple))
        .style(card_style)
        .padding(Padding::uniform(1));

    let recent_inner = recent_block.inner(columns[1]);

    let mut recent_lines = vec![
        Line::from(Span::styled(
            "  История -> Последние 15 прослушанных",
            Style::default()
                .fg(muted)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    if app.history.is_empty() {
        recent_lines.push(Line::from(Span::styled(
            "  История пока пуста",
            Style::default().fg(muted),
        )));
    } else {
        for (i, track) in app.history.iter().take(15).enumerate() {
            let title = format_title(track);

            let max_width =
                (recent_inner.width as usize).saturating_sub(8);

            let display_title = truncate_text(&title, max_width);

            let number_style = Style::default().fg(purple);

            let title_style = if i == 0 {
                Style::default()
                    .fg(white)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };

            recent_lines.push(Line::from(vec![
                Span::styled(
                    format!(" {:02} ", i + 1),
                    number_style,
                ),
                Span::styled(
                    display_title,
                    title_style,
                ),
            ]));
        }
    }

    f.render_widget(
        Paragraph::new(recent_lines)
            .block(recent_block)
            .wrap(ratatui::widgets::Wrap { trim: true }),
        columns[1],
    );

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(
            " ESC ",
            Style::default()
                .fg(bg)
                .bg(accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " Закрыть статистику ",
            Style::default().fg(muted),
        ),
        Span::styled(
            "•",
            Style::default().fg(purple),
        ),
        Span::styled(
            " Fishpot",
            Style::default().fg(accent),
        ),
    ]))
    .alignment(ratatui::layout::Alignment::Center);

    f.render_widget(footer, layout[2]);
}

pub fn render_folder_picker(f: &mut Frame, app: &App) {
    let area = centered_rect(50, 60, f.area());
    f.render_widget(Clear, area);

    let block = Block::bordered()
        .title(" Выберите папку (Enter — выбрать, Esc — отмена) ")
        .title_alignment(ratatui::layout::Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Yellow))
        .style(Style::default().bg(Color::Rgb(15, 15, 20)));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let items: Vec<ListItem> = app.picker.items.iter().enumerate().map(|(i, item)| {
        let style = if i == app.picker.selected {
            Style::default().bg(parse_hex(&app.config.theme.selected_bg)).fg(Color::White)
        } else {
            Style::default().fg(Color::Gray)
        };
        ListItem::new(item.display_name.clone()).style(style)
    }).collect();

    let mut state = ListState::default();
    if !items.is_empty() {
        state.select(Some(app.picker.selected));
    }

    f.render_stateful_widget(List::new(items).scroll_padding(3), inner, &mut state);
}

pub fn render_queue(f: &mut Frame, app: &App) {
    let area = centered_rect(76, 72, f.area());

    f.render_widget(Clear, area);

    let accent = Color::Rgb(191, 0, 255);
    let accent_dim = Color::Rgb(105, 35, 140);

    let bg = Color::Rgb(13, 10, 19);
    let selected_bg = Color::Rgb(52, 20, 70);

    let text = Color::Rgb(235, 225, 245);
    let muted = Color::Rgb(145, 130, 160);
    let separator = Color::Rgb(65, 42, 80);

    let block = Block::bordered()
        .title(Line::from(vec![
            Span::styled(" ◆ ", Style::default().fg(accent)),
            Span::styled(
                "PLAYBACK QUEUE",
                Style::default()
                    .fg(accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ◆ ", Style::default().fg(accent)),
        ]))
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent))
        .style(Style::default().bg(bg))
        .padding(Padding {
            left: 2,
            right: 2,
            top: 1,
            bottom: 1,
        });

    let inner = block.inner(area);

    f.render_widget(block, area);

    let chunks = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
        Constraint::Length(2),
    ])
    .split(inner);

    let count = app.queue.len();

    let info = Paragraph::new(Line::from(vec![
        Span::styled(
            format!(" ♪ {} ", count),
            Style::default()
                .fg(accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            if count == 1 { "TRACK" } else { "TRACKS" },
            Style::default()
                .fg(accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "     │     ",
            Style::default().fg(separator),
        ),
        Span::styled(
            "Next track plays first",
            Style::default().fg(muted),
        ),
    ]))
    .alignment(Alignment::Center)
    .style(Style::default().bg(bg));

    f.render_widget(info, chunks[0]);

    let top_separator = Paragraph::new(
        "─".repeat(chunks[1].width as usize),
    )
    .style(Style::default().fg(separator).bg(bg));

    f.render_widget(top_separator, chunks[1]);

    let items: Vec<ListItem> = app.queue
        .iter()
        .enumerate()
        .map(|(i, track)| {
            let number = format!("{:02}", i + 1);

            let artist = track.artist
                .as_deref()
                .unwrap_or("Unknown");

            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {} ", number),
                    Style::default()
                        .fg(accent)
                        .add_modifier(Modifier::BOLD),
                ),

                Span::styled(
                    "│ ",
                    Style::default().fg(separator),
                ),

                Span::styled(
                    track.title.clone(),
                    Style::default()
                        .fg(text)
                        .add_modifier(Modifier::BOLD),
                ),

                Span::styled(
                    format!("  {}", artist),
                    Style::default().fg(muted),
                ),
            ]))
            .style(Style::default().bg(bg))
        })
        .collect();

    if app.queue.is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "♫",
                    Style::default()
                        .fg(accent)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "Queue is empty",
                    Style::default()
                        .fg(text)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    "Добавьте треки для воспроизведения",
                    Style::default().fg(muted),
                ),
            ]),
        ])
        .alignment(Alignment::Center)
        .style(Style::default().bg(bg));

        f.render_widget(empty, chunks[2]);
    } else {
        let mut state = ListState::default();

        state.select(Some(
            app.queue_selected.min(app.queue.len() - 1),
        ));

        let list = List::new(items)
            .style(Style::default().bg(bg))
            .highlight_style(
                Style::default()
                    .bg(selected_bg)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▸ ");

        f.render_stateful_widget(list, chunks[2], &mut state);
    }

    let bottom_separator = Paragraph::new(
        "─".repeat(chunks[3].width as usize),
    )
    .style(Style::default().fg(separator).bg(bg));

    f.render_widget(bottom_separator, chunks[3]);

    let key = Style::default()
        .fg(accent)
        .add_modifier(Modifier::BOLD);

    let label = Style::default().fg(muted);

    let footer = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(" ↑↓ ", key),
            Span::styled("Навигация", label),

            Span::raw("   "),

            Span::styled(" ENTER ", key),
            Span::styled("Играть", label),

            Span::raw("   "),

            Span::styled(" DEL ", key),
            Span::styled("Удалить", label),

            Span::raw("   "),

            Span::styled(" C ", key),
            Span::styled("Очистить", label),

            Span::raw("   "),

            Span::styled(" ESC ", key),
            Span::styled("Закрыть", label),
        ]),
        Line::from(vec![
            Span::styled(
                "◆ ",
                Style::default().fg(accent),
            ),
            Span::styled(
                "Your music. Your order.",
                Style::default()
                    .fg(accent_dim)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]),
    ])
    .alignment(Alignment::Center)
    .style(Style::default().bg(bg));

    f.render_widget(footer, chunks[4]);
}

pub fn render_recommendation_picker(f: &mut Frame, app: &App) {
    use crate::app::state::RecommendationMode;

    let area = centered_rect(76, 62, f.area());
    f.render_widget(Clear, area);

    let accent = parse_hex(&app.config.theme.accent_color);
    let selected_bg = parse_hex(&app.config.theme.selected_bg);

    let bg = Color::Rgb(13, 12, 19);
    let muted = Color::Rgb(135, 128, 155);
    let text = Color::Rgb(225, 220, 240);
    let description = Color::Rgb(155, 145, 180);
    let separator = Color::Rgb(65, 53, 85);

    let block = Block::bordered()
        .title(Line::from(vec![
            Span::styled(" ◈ ", Style::default().fg(accent)),
            Span::styled(
                "SOURCE OF RECOMMENDATIONS",
                Style::default()
                    .fg(accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ◈ ", Style::default().fg(accent)),
        ]))
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent))
        .style(Style::default().bg(bg))
        .padding(Padding {
            left: 2,
            right: 2,
            top: 1,
            bottom: 1,
        });

    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(1),
        Constraint::Length(2),
    ])
    .split(inner);

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "Выберите источник для ",
            Style::default().fg(text),
        ),
        Span::styled(
            "генерации рекомендаций",
            Style::default()
                .fg(accent)
                .add_modifier(Modifier::BOLD),
        ),
    ]))
    .alignment(Alignment::Center);

    f.render_widget(header, chunks[1]);

    let separator_line = Paragraph::new(
        "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    )
    .style(Style::default().fg(separator))
    .alignment(Alignment::Center);

    f.render_widget(separator_line, chunks[2]);

    let modes = RecommendationMode::all();

    let items: Vec<ListItem> = modes
        .iter()
        .map(|&mode| {
            let is_current = mode == app.recommendations.mode;

            let marker = if is_current { "◉" } else { "○" };

            let marker_color = if is_current {
                accent
            } else {
                muted
            };

            let line = Line::from(vec![
                Span::styled(
                    format!(" {} ", marker),
                    Style::default()
                        .fg(marker_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<19}", mode.label()),
                    Style::default()
                        .fg(text)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "  │  ",
                    Style::default().fg(separator),
                ),
                Span::styled(
                    mode.description(),
                    Style::default().fg(description),
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(
        app.recommendations.source_picker_selected,
    ));

    let list = List::new(items)
        .highlight_style(
            Style::default()
                .bg(selected_bg)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    f.render_stateful_widget(list, chunks[3], &mut state);

    let footer_separator = Paragraph::new(
        "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    )
    .style(Style::default().fg(separator))
    .alignment(Alignment::Center);

    f.render_widget(footer_separator, chunks[4]);

    let key_style = Style::default()
        .fg(accent)
        .add_modifier(Modifier::BOLD);

    let label_style = Style::default().fg(muted);

    let footer = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(" ↑ ↓ ", key_style),
            Span::styled("Навигация", label_style),
            Span::styled("     ", label_style),
            Span::styled(" ENTER ", key_style),
            Span::styled("Выбрать источник", label_style),
            Span::styled("     ", label_style),
            Span::styled(" ESC ", key_style),
            Span::styled("Назад", label_style),
        ]),
        Line::from(vec![
            Span::styled(
                "◈ ",
                Style::default().fg(accent),
            ),
            Span::styled(
                "Выбранный источник определяет базу рекомендаций",
                Style::default().fg(muted),
            ),
        ]),
    ])
    .alignment(Alignment::Center);

    f.render_widget(footer, chunks[5]);
}
