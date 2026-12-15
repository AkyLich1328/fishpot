use std::io;
use crate::services::ytdlp::Track; 
use crate::services::{recommend, mpris, lyrics}; 
use super::state::{RepeatMode, LocalItem,PlaybackSource};
use super::App;
use super::state::CoverState;

impl App {
    pub fn handle_track_end(&mut self) {
        self.last_eof = true;

        if self.consecutive_errors >= 5 {
            self.radio_mode = false;
            self.consecutive_errors = 0;
            self.set_temp_status("Радио остановлено: слишком много ошибок", 5);

            if let Some(mpv) = &self.mpv {
                let _ = mpv.set_pause(true);
            }

            return;
        }

        // 1. Очередь всегда имеет приоритет.
        while let Some(track) = self.queue.pop_front() {
            match self.play_track_from(track, PlaybackSource::Queue) {
                Ok(()) => {
                    self.set_temp_status("▶ Воспроизведение из очереди", 3);
                    return;
                }
                Err(e) => {
                    self.status = format!("Ошибка трека из очереди: {}", e);
                }
            }
        }

        // 2. Радио.
        if self.radio_mode {
            if let Some(current) = &self.current {
                let seed = current.clone();
                let (tx, rx) = std::sync::mpsc::channel();

                std::thread::spawn(move || {
                    let mut existing = std::collections::HashSet::new();
                    existing.insert(seed.id.clone());
                    existing.insert(recommend::normalize(&seed.title));

                    let recs = recommend::generate(vec![seed], existing);
                    let _ = tx.send(recs.into_iter().next().map(|r| r.track));
                });

                self.radio_rx = Some(rx);
                self.set_temp_status("Радио: подбор следующего трека...", 2);
                return;
            }
        }

        // 3. Повтор текущего трека.
        if self.repeat_mode == RepeatMode::One {
            if let Some(track) = &self.current {
                let track = track.clone();

                if let Err(e) = self.play_track(track) {
                    self.status = format!("Ошибка повтора трека: {}", e);
                }
            }

            return;
        }

        // 4. Обычное продолжение текущего источника.
        self.play_next_auto();
    }

    pub fn play_next_auto(&mut self) {
        match self.playback_source {
            PlaybackSource::Local => {
                if self.local_items.is_empty() {
                    return;
                }

                let current_id = self.current.as_ref().map(|t| &t.id);

                let pos = self.local_items.iter().position(|item| {
                    match item {
                        LocalItem::File(track) => {
                            Some(&track.id) == current_id
                        }
                        LocalItem::Dir(_) => false,
                    }
                }).unwrap_or(self.local_selected);

                let mut next_idx = pos + 1;

                loop {
                    if next_idx >= self.local_items.len() {
                        if self.repeat_mode == RepeatMode::All {
                            next_idx = 0;
                        } else {
                            if let Some(mpv) = &self.mpv {
                                let _ = mpv.set_pause(true);
                            }

                            self.status = "Конец списка".into();
                            return;
                        }
                    }

                    if let LocalItem::File(track) = &self.local_items[next_idx] {
                        let track = track.clone();
                        self.local_selected = next_idx;

                        let _ = self.play_track_from(
                            track,
                            PlaybackSource::Local,
                        );
                        return;
                    }

                    next_idx += 1;
                }
            }

            PlaybackSource::YouTube
            | PlaybackSource::SoundCloud => {
                if self.results.is_empty() {
                    return;
                }

                let current_id = self.current.as_ref().map(|t| &t.id);

                let pos = self.results.iter().position(|track| {
                    Some(&track.id) == current_id
                }).unwrap_or(self.selected);

                let mut next_idx = pos + 1;

                if next_idx >= self.results.len() {
                    if self.repeat_mode == RepeatMode::All {
                        next_idx = 0;
                    } else {
                        if let Some(mpv) = &self.mpv {
                            let _ = mpv.set_pause(true);
                        }

                        self.status = "Конец списка".into();
                        return;
                    }
                }

                self.selected = next_idx;

                let track = self.results[next_idx].clone();
                let source = self.playback_source;

                let _ = self.play_track_from(track, source);
            }

            PlaybackSource::Recommendations => {
                if self.recommendations.items.is_empty() {
                    return;
                }

                let next_idx =
                    self.recommendations.selected + 1;

                let next_idx = if next_idx >= self.recommendations.items.len() {
                    if self.repeat_mode == RepeatMode::All {
                        0
                    } else {
                        if let Some(mpv) = &self.mpv {
                            let _ = mpv.set_pause(true);
                        }

                        self.status = "Конец рекомендаций".into();
                        return;
                    }
                } else {
                    next_idx
                };

                self.recommendations.selected = next_idx;

                let track = self.recommendations.items[next_idx]
                    .track
                    .clone();

                let _ = self.play_track_from(
                    track,
                    PlaybackSource::Recommendations,
                );
            }

            PlaybackSource::Bookmarks => {
                let items = self.get_saved_items();

                if items.is_empty() {
                    return;
                }

                let current_id = self.current.as_ref().map(|t| &t.id);

                let current_pos = items.iter().position(|item| {
                    match item {
                        super::state::SavedItem::Track { track, .. } => {
                            Some(&track.id) == current_id
                        }
                        _ => false,
                    }
                }).unwrap_or(self.saved_selected);

                let mut next_idx = current_pos + 1;

                for _ in 0..items.len() {
                    if next_idx >= items.len() {
                        if self.repeat_mode == RepeatMode::All {
                            next_idx = 0;
                        } else {
                            if let Some(mpv) = &self.mpv {
                                let _ = mpv.set_pause(true);
                            }

                            self.status = "Конец закладок".into();
                            return;
                        }
                    }

                    if let super::state::SavedItem::Track { track, .. } =
                        &items[next_idx]
                    {
                        let track = track.clone();
                        self.saved_selected = next_idx;

                        let _ = self.play_track_from(
                            track,
                            PlaybackSource::Bookmarks,
                        );
                        return;
                    }

                    next_idx += 1;
                }
            }

            PlaybackSource::Radio => {
                if let Some(current) = &self.current {
                    let seed = current.clone();
                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let mut existing = std::collections::HashSet::new();
                        existing.insert(seed.id.clone());
                        existing.insert(recommend::normalize(&seed.title));
                        let recs = recommend::generate(vec![seed], existing);
                        let _ = tx.send(recs.into_iter().next().map(|r| r.track));
                    });
                    self.radio_rx = Some(rx);
                    self.set_temp_status("Радио: подбор трека...", 3);
                } else {
                    self.status = "Радио: нет текущего трека".into();
                }
            }

            PlaybackSource::Queue => {
                if let Some(track) = self.queue.pop_front() {
                    let _ = self.play_track_from(
                        track,
                        PlaybackSource::Queue,
                    );
                }
            }

            PlaybackSource::External | PlaybackSource::None => {
                self.set_temp_status("Источник следующего трека не найден", 2);
            }
        }
    }

    /// Запускает трек и одновременно устанавливает его источник
    pub fn play_track_from(&mut self,track: Track,source: PlaybackSource) -> io::Result<()> {
        self.playback_source = source;
        self.play_track(track)?;
        Ok(())
    }

    pub fn play_track(&mut self, t: Track) -> io::Result<()> {
        
        let is_retry = self.current.as_ref().map(|c| c.id == t.id).unwrap_or(false)
        && self.retry_count > 0;

        if !is_retry { self.retry_count = 0; }

        self.no_progress_since = None;
        self.last_eof = false;
        self.time_pos = 0.0;
        self.duration = 0.0;
        self.pending_seek = None;
        self.track_started_at = Some(std::time::Instant::now());

        if let Some(tx) = &self.mpris_update_tx {
            let artist = t.artist
                .as_deref()
                .filter(|a| !a.is_empty() && *a != "Unknown")
                .unwrap_or("Unknown")
                .to_string();
            let _ = tx.send(mpris::MprisUpdate::Metadata(t.title.clone(), artist));
            let _ = tx.send(mpris::MprisUpdate::Status(true));
        }


        if let Some(mpv) = &self.mpv {
            mpv.reset_eof();

            let mut played = false;
            if let Some(path) = &t.local_path {
                if std::path::Path::new(path).exists() {
                    mpv.play(path)?;
                    played = true;
                }
            }
            if !played {
                mpv.play(&t.url())?;
            }
        }

        if !is_retry {
            let title = t.title.clone();
            let artist = t.artist.clone().unwrap_or_else(|| "Unknown".to_string());
            std::thread::spawn(move || {
                if let Err(e) = notify_rust::Notification::new()
                    .summary("🐟 Fishpot")
                    .body(&format!("Сейчас играет: {} - {}", artist, title))
                    .show()
                {
                    eprintln!("[NOTIFY ERROR] {}", e);
                }
            });
        }

        let window_title = format!("🐟 {} - Fishpot", t.title);
        let _ = crossterm::execute!(std::io::stdout(), crossterm::terminal::SetTitle(&window_title));

        self.current = Some(t.clone());

        self.history.insert(0, t.clone());
        self.history.truncate(100);

        if let Some(parent) = self.history_file.parent() { let _ = std::fs::create_dir_all(parent); }
        if let Ok(json) = serde_json::to_string_pretty(&self.history) {
            if let Err(e) = std::fs::write(&self.history_file, json) { self.status = format!("Ошибка записи истории: {}", e); }
        }

        self.lyrics_data = None;
        self.lyrics_scroll = None;
        let title = t.title.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(lyrics::fetch_lyrics(&title).unwrap_or_else(|_| vec![(-1.0, "Текст не найден".to_string())]));
        });
        self.lyrics_rx = Some(rx);

        self.cover_rx = None;
        self.cover_image = None;
        self.cover_state = CoverState::Loading;

        let (tx, rx) = std::sync::mpsc::channel();
        self.cover_rx = Some(rx);

        let t_bg = t.clone();
        std::thread::spawn(move || {
            let img = crate::services::cover::load_image(&t_bg);
            let _ = tx.send(img);
        });

        

        Ok(())
    }

    pub fn play_next(&mut self) -> io::Result<()> {
        while let Some(track) = self.queue.pop_front() {
            match self.play_track_from(track, PlaybackSource::Queue) {
                Ok(()) => {
                    self.set_temp_status("▶ Следующий трек из очереди", 3);
                    return Ok(());
                }

                Err(e) => {
                    self.set_temp_status(
                        &format!("Ошибка трека из очереди: {}", e),
                        4,
                    );
                }
            }
        }

        self.play_next_auto();

        Ok(())
    }

    /// Добавляет трек в конец очереди.
    pub fn queue_add(&mut self, track: Track) {
        let title = track.title.clone();
        self.queue.push_back(track);
        self.set_temp_status(
            &format!("Добавлено в очередь: {}", title),
            3,
        );
    }

    /// Добавляет трек в начало очереди.
    pub fn queue_play_next(&mut self, track: Track) {
        let title = track.title.clone();

        self.queue.push_front(track);

        self.set_temp_status(
            &format!("Следующим будет: {}", title),
            3,
        );
    }

    /// Удаляет трек из очереди по индексу.
    pub fn queue_remove(&mut self, index: usize) -> bool {
        if index >= self.queue.len() {
            return false;
        }
        self.queue.remove(index);
        if self.queue_selected >= self.queue.len() && self.queue_selected > 0 {
            self.queue_selected -= 1;
        }
        self.set_temp_status("Трек удалён из очереди", 3);
        true
    }

    /// Перемещает трек внутри очереди.
    pub fn queue_move(&mut self, from: usize, to: usize) {
        let len = self.queue.len();

        if from >= len || to >= len || from == to {
            return;
        }

        if let Some(track) = self.queue.remove(from) {
            self.queue.insert(to, track);
            self.queue_selected = to;
        }
    }

    /// Очищает очередь.
    pub fn queue_clear(&mut self) {
        let count = self.queue.len();
        self.queue.clear();
        self.set_temp_status(
            &format!("Очередь очищена ({} треков)", count),
            3,
        );
    }

}