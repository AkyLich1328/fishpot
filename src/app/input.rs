use std::fs;
use std::sync::mpsc;
use std::path::PathBuf;
use super::App; // <--- Чтобы impl App работал
use super::state::*;
use crate::services::{ytdlp, mpris};
use crossterm::event::KeyCode;
use crossterm::execute;
use crossterm::terminal::SetTitle;

use std::io;


impl App {
    pub fn handle_key(&mut self, code: KeyCode) -> io::Result<bool> {
        // =====================================================================
        // УРОВЕНЬ 1: ОКНА ПОДТВЕРЖДЕНИЯ (Блокируют всё остальное)
        // Пока висит окно "Удалить? (y/n)", никакие другие клавиши не работают
        // =====================================================================

        if self.picker.open {
            match code {
                KeyCode::Esc => self.picker.open = false,
                KeyCode::Up | KeyCode::Char('k') => {
                    self.picker.selected = self.picker.selected.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if self.picker.selected + 1 < self.picker.items.len() {
                        self.picker.selected += 1;
                    }
                }
                KeyCode::Enter => {
                    if let Some(item) = self.picker.items.get(self.picker.selected) {
                        if let Some(action) = self.picker.action.take() {
                            match action {
                                super::state::PickerAction::SaveBookmark { track } => {
                                    if let Some(path) = &item.bookmark_path {
                                        // Сохраняем в выбранную папку закладок
                                        let mut cur = &mut self.saved_tree;
                                        for &idx in path {
                                            cur = &mut cur.folders[idx];
                                        }
                                        if !cur.tracks.iter().any(|t| t.id == track.id) {
                                            cur.tracks.push(track);
                                            self.save_bookmarks();
                                            self.set_temp_status(&format!("Сохранено в: {}", item.display_name),1);
                                        }
                                    }
                                }
                                super::state::PickerAction::Download { track } => {
                                    let (display_name, local_path) = match self.picker.items.get(self.picker.selected) {
                                        Some(item) => (item.display_name.clone(), item.local_path.clone()),
                                        None => (String::new(), None),
                                    };
                                    if let Some(path) = local_path {
                                        // Запускаем скачивание в выбранную локальную папку
                                        self.set_temp_status(&format!("Скачивание в {}...", display_name),3);
                                        let (tx, rx) = mpsc::channel();
                                        let t_clone = track.clone();
                                        let p_clone = path.clone();
                                        std::thread::spawn(move || {
                                            ytdlp::download(&t_clone, &p_clone, tx);
                                        });
                                        self.download_rx = Some((track.id.clone(), rx));
                                        self.download_percent = Some(0.0);
                                    }
                                }

                                super::state::PickerAction::MoveBookmark { track, source_path } => {
                                    if let Some(dest_path) = &item.bookmark_path {
                                        // Проверяем, не пытаемся ли переместить в ту же папку
                                        if source_path != *dest_path {
                                            // 1. Удаляем из старой папки
                                            let mut old_cur = &mut self.saved_tree;
                                            for &idx in &source_path {
                                                old_cur = &mut old_cur.folders[idx];
                                            }
                                            old_cur.tracks.retain(|t| t.id != track.id);

                                            // 2. Добавляем в новую
                                            let mut new_cur = &mut self.saved_tree;
                                            for &idx in dest_path {
                                                new_cur = &mut new_cur.folders[idx];
                                            }
                                            if !new_cur.tracks.iter().any(|t| t.id == track.id) {
                                                new_cur.tracks.push(track);
                                            }
                                            
                                            self.save_bookmarks();
                                            self.set_temp_status(&format!("Перемещено в: {}", item.display_name), 3);
                                        }
                                    }
                                }
                                super::state::PickerAction::MoveLocalFile { source_path } => {
                                    if let Some(dest_dir) = &item.local_path {
                                        if let Some(filename) = source_path.file_name() {
                                            let dest_path = dest_dir.join(filename);
                                            // Проверяем, чтобы не переместить файл сам в себя
                                            if source_path != dest_path {
                                                if std::fs::rename(&source_path, &dest_path).is_ok() {
                                                    self.set_temp_status(&format!("Перемещено в: {}", item.display_name), 3);
                                                    self.refresh_local();
                                                } else {
                                                    self.set_temp_status("Ошибка перемещения файла",1);
                                                }
                                            }
                                        }
                                    }
                                }

                            }
                        }
                    }
                    self.picker.open = false;
                }
                _ => {}
            }
            return Ok(false);
        }

        if self.recommendations.source_picker_open {
            match code {
                KeyCode::Esc | KeyCode::Char('y') => {
                    self.recommendations.source_picker_open = false;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.recommendations.source_picker_selected =
                        self.recommendations.source_picker_selected.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    let modes = RecommendationMode::all();
                    if self.recommendations.source_picker_selected + 1 < modes.len() {
                        self.recommendations.source_picker_selected += 1;
                    }
                }
                KeyCode::Enter => {
                    let modes = RecommendationMode::all();
                    if let Some(&mode) = modes.get(self.recommendations.source_picker_selected) {
                        self.recommendations.mode = mode;
                        self.recommendations.source_picker_open = false;
                        self.start_recommendation_fetch();
                    }
                }
                _ => {}
            }
            return Ok(false);
        }

        //Для локальных файлов
        if let Some(path) = &self.confirm_delete {
            match code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    let p = path.clone();
                    self.confirm_delete = None;

                    let result = if p.is_dir() {
                        fs::remove_dir_all(&p)
                    } else {
                        fs::remove_file(&p)
                    };
                    if let Err(e) = result {
                        self.set_temp_status(&format!("Ошибка удаления: {}", e),1);
                    } else {
                        self.set_temp_status("Успешно удалено",1);
                        self.refresh_local();
                    }
                    return Ok(false);
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.confirm_delete = None;
                    self.set_temp_status("Отменено",1);
                    return Ok(false);
                }
                _ => return Ok(false), 
            }
        }

        //Для закладок
        if let Some(item) = &self.confirm_delete_bookmark {
            match code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    let item = item.clone();
                    self.confirm_delete_bookmark = None;

                    match item {
                        SavedItem::Folder { index, .. } => {
                            self.get_current_folder_mut().folders.remove(index);
                        }
                        SavedItem::Track { index, .. } => {
                            self.get_current_folder_mut().tracks.remove(index);
                        }
                    }
                    self.save_bookmarks();

                    let n = self.get_saved_items().len();
                    if self.saved_selected >= n && n > 0 {
                        self.saved_selected = n - 1;
                    }
                    self.set_temp_status("Удалено из закладок",1);
                    return Ok(false);
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.confirm_delete_bookmark = None;
                    self.set_temp_status("Отменено",1);
                    return Ok(false);
                }
                _ => return Ok(false),
            }
        }

        // =====================================================================
        // УРОВЕНЬ 2: ВСПЛЫВАЮЩИЕ ОКНА (Справка, Текст)
        // Они перехватывают управление, чтобы буквы не срабатывали как команды.
        // =====================================================================

        if self.queue_window_open {
                match code {
                    KeyCode::Esc | KeyCode::Char('e') => { self.queue_window_open = false; }
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.queue_selected = self.queue_selected.saturating_sub(1);
                    }

                    KeyCode::Down | KeyCode::Char('j') => {
                        if !self.queue.is_empty() {
                            self.queue_selected = (self.queue_selected + 1)
                                .min(self.queue.len() - 1);
                        }
                    }

                    KeyCode::Char('K') => {
                        if self.queue_selected > 0 {
                            let from = self.queue_selected;
                            self.queue_move(from, from - 1);
                        }
                    }

                    KeyCode::Char('J') => {
                        if self.queue_selected + 1 < self.queue.len() {
                            let from = self.queue_selected;
                            self.queue_move(from, from + 1);
                        }
                    }

                    KeyCode::Delete => { self.queue_remove(self.queue_selected); }

                    KeyCode::Char('c') | KeyCode::Char('C') => { self.queue_clear(); }

                    KeyCode::Enter => {
                        if self.queue_selected < self.queue.len() {
                            if let Some(track) = self.queue.remove(self.queue_selected) {
                                match self.play_track(track) {
                                    Ok(()) => {
                                        self.queue_selected = 0;
                                        self.queue_window_open = false;
                                    }
                                    Err(e) => {
                                        self.set_temp_status(
                                            &format!("Ошибка воспроизведения: {}", e),
                                            4,
                                        );
                                    }
                                }
                            }
                        }
                    }

                    _ => {}
                }

                return Ok(false);
            }

        if self.show_help { self.show_help = false; return Ok(false); }

        if self.stats_window_open {
            match code {
                KeyCode::Esc | KeyCode::Char('S') => {
                    self.stats_window_open = false;
                    return Ok(false);
                }
                
                _ => {}
            }
        }

        if self.show_lyrics {
            match code {
                KeyCode::Esc | KeyCode::Char('T') => {
                    self.show_lyrics = false;
                    return Ok(false);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.lyrics_scroll = Some(self.lyrics_scroll.unwrap_or(0).saturating_sub(1));
                    return Ok(false);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.lyrics_scroll = Some(self.lyrics_scroll.unwrap_or(0) + 1);
                    return Ok(false);
                }
                KeyCode::Char('a') => {
                    self.lyrics_scroll = None;
                    return Ok(false);
                }
                KeyCode::Char('1') => {
                    self.start_translation(TranslationLang::Russian);
                    return Ok(false);
                }
                KeyCode::Char('2') => {
                    self.start_translation(TranslationLang::Ukrainian);
                    return Ok(false);
                }
                KeyCode::Char('3') => {
                    self.start_translation(TranslationLang::English);
                    return Ok(false);
                }
                KeyCode::Char('4') => {
                    self.start_translation(TranslationLang::Original);
                    return Ok(false);
                }
                _ => {}
            }
        }

        // =====================================================================
        // УРОВЕНЬ 3: РЕЖИМЫ ВВОДА (Поиск, перемотка, переименование и т.д.)
        // Если мы печатаем текст, глобальные горячие клавиши не должны работать.
        // =====================================================================

        if self.mode != Mode::Normal {
            match code {
                KeyCode::Enter => {
                    let input = self.input.trim().to_string();
                    if !input.is_empty() {
                        match self.mode {
                            Mode::Searching => {
                                self.set_temp_status(&format!("Поиск в {}...", self.search_source.label()), 5);
                                let (tx, rx) = mpsc::channel();
                                let q = input.clone();
                                let src = self.search_source;
                                std::thread::spawn(move || {
                                    let result = match src {
                                        SearchSource::YouTube => ytdlp::search_youtube(&q, 60),
                                        SearchSource::SoundCloud => ytdlp::search_soundcloud(&q, 60),
                                    };
                                    let _ = tx.send(result);
                                });
                                self.search_rx = Some(rx);
                            }
                            Mode::Seeking => {
                                if let Some(secs) = parse_time(&input) {
                                    if secs >= 0.0 && secs <= self.duration {
                                        if let Some(mpv) = &self.mpv {
                                            let _ = mpv.seek(secs);
                                        }
                                    }
                                }
                                self.mode = Mode::Normal;
                            }
                            Mode::Importing => {
                                self.set_temp_status("Скачивание плейлиста...",1);
                                let (tx, rx) = mpsc::channel();
                                let dir = self.current_dir.clone();
                                std::thread::spawn(move || {
                                    ytdlp::download_playlist(&input, &dir, tx);
                                });
                                self.import_rx = Some(rx);
                                self.download_percent = Some(0.0);
                            }
                            Mode::CreatingDir => {
                                let new_dir = self.current_dir.join(&input);
                                match fs::create_dir_all(&new_dir) {
                                    Ok(_) => {
                                        self.set_temp_status(&format!("Папка '{}' создана", input),1);
                                        self.refresh_local();
                                    }
                                    Err(e) => {
                                        self.set_temp_status(&format!("Ошибка создания папки: {}", e),1);
                                    }
                                }
                                self.mode = Mode::Normal;
                            }
                            Mode::CreatingBookmarkFolder => {
                                self.get_current_folder_mut().folders.push(BookmarkFolder {
                                    name: input,
                                    folders: Vec::new(),
                                    tracks: Vec::new(),
                                });
                                self.save_bookmarks();
                                self.set_temp_status("Папка закладок создана",1);
                                self.mode = Mode::Normal;
                            }
                            Mode::RenamingBookmarkFolder => {
                                if let Some(idx) = self.bookmark_index_to_rename.take() {
                                    self.get_current_folder_mut().folders[idx].name = input;
                                    self.save_bookmarks();
                                }
                                self.mode = Mode::Normal;
                            }

                            Mode::RenamingBookmarkTrack => {
                                if let Some(idx) = self.bookmark_track_index_to_rename.take() {
                                    let folder = self.get_current_folder_mut();
                                    if let Some(track) = folder.tracks.get_mut(idx) {
                                        track.title = input;
                                    }
                                    self.save_bookmarks();
                                }
                                self.mode = Mode::Normal;
                            }

                            Mode::RenamingFile => {
                                if let Some(old_path) = self.file_to_rename.take() {
                                    let ext =
                                        old_path.extension().and_then(|e| e.to_str()).unwrap_or("");
                                    let new_name = if ext.is_empty() {
                                        input
                                    } else {
                                        format!("{}.{}", input, ext)
                                    };
                                    if let Err(e) =
                                        fs::rename(&old_path, self.current_dir.join(new_name))
                                    {
                                        self.set_temp_status(&format!("Ошибка: {}", e),1);
                                    } else {
                                        self.set_temp_status("Переименовано",1);
                                    }
                                }
                                self.mode = Mode::Normal;
                                self.refresh_local();
                            }
                            Mode::SleepTimer => {
                                if let Ok(mins) = input.parse::<u64>() {
                                    self.sleep_timer = Some(std::time::Instant::now() + std::time::Duration::from_secs(mins * 60));
                                    self.status = format!("Таймер сна: {} мин", mins);
                                } else {
                                    self.set_temp_status("Неверный формат. Введите минуты.",2);
                                }
                                self.mode = Mode::Normal;
                            }
                            _ => {}
                        }
                    } else {
                        self.mode = Mode::Normal;
                    }
                }
                KeyCode::Esc => {
                    if self.mode == Mode::FilteringLocal {
                        self.local_filter.clear();
                        self.refresh_local();
                    }
                    self.mode = Mode::Normal;
                }

                KeyCode::Tab if self.mode == Mode::Searching => {
                    self.search_source = self.search_source.next();
                    self.set_temp_status(&format!("Источник: {}", self.search_source.label()), 2);
                    return Ok(false);
                }

                KeyCode::Char(c) => {
                    if self.mode == Mode::FilteringLocal {
                        self.local_filter.push(c);
                        self.refresh_local();
                    } else {
                        self.input.push(c);
                    }
                }
                KeyCode::Backspace => {
                    if self.mode == Mode::FilteringLocal {
                        self.local_filter.pop();
                        self.refresh_local();
                    } else {
                        self.input.pop();
                    }
                }
                _ => {}
            }
            return Ok(false); // Завершаем обработку, чтобы не сработали глобальные клавиши
        }

        // =====================================================================
        // УРОВЕНЬ 4: КОНТЕКСТНЫЕ ДЕЙСТВИЯ (Зависят от фокуса: Local или Saved)
        // ВАЖНО: Эти блоки идут ДО глобальных, чтобы перехватывать 'd', 'r', 'f'
        // =====================================================================
        match code {
            KeyCode::Char('r') if self.focus == Focus::Recommendations => {
                self.start_recommendation_fetch();
            }

            KeyCode::Char('x') if self.focus == Focus::Recommendations => {
                if let Some(rec) = self.recommendations.items.get(self.recommendations.selected) {
                    let id = rec.track.id.clone();
                    let title = rec.track.title.clone();
                    
                    self.blacklist.insert(id);
                    let _ = fs::write(&self.blacklist_file, serde_json::to_string_pretty(&self.blacklist).unwrap_or_default());
                    
                    self.recommendations.items.remove(self.recommendations.selected);
                    
                    if self.recommendations.selected >= self.recommendations.items.len() && self.recommendations.selected > 0 {
                        self.recommendations.selected -= 1;
                    }
                    
                    self.set_temp_status(&format!("В блэклист добавлено: {}", title),1);
                }
            }

            KeyCode::Char('m') if self.focus == Focus::Saved => {
                self.mode = Mode::CreatingBookmarkFolder;
                self.input.clear();
            }

            KeyCode::Char('M') if self.focus == Focus::Saved => {
                if let Some(SavedItem::Track { track, .. }) = self.get_saved_items().get(self.saved_selected) {
                    let track_clone = track.clone();
                    let source_path = self.saved_path.clone();
                    
                    self.picker.items.clear();
                    let mut items = Vec::new();
                    Self::collect_folders_for_picker(&self.saved_tree, &mut items, Vec::new(), "");
                    self.picker.items = items;
                    
                    self.picker.action = Some(super::state::PickerAction::MoveBookmark { 
                        track: track_clone, 
                        source_path 
                    });
                    self.picker.open = true;
                    self.picker.selected = 0;
                }
            }

            KeyCode::Char('r') if self.focus == Focus::Saved => {
                match self.get_saved_items().get(self.saved_selected) {
                    Some(SavedItem::Folder { index, name }) => {
                        self.mode = Mode::RenamingBookmarkFolder;
                        self.bookmark_index_to_rename = Some(*index);
                        self.input = name.clone();
                    }
                    Some(SavedItem::Track { index, track }) => {
                        self.mode = Mode::RenamingBookmarkTrack;
                        self.bookmark_track_index_to_rename = Some(*index);
                        self.input = track.title.clone();
                    }
                    None => {}
                }
            }
            KeyCode::Char('d') if self.focus == Focus::Saved => {
                if let Some(item) = self.get_saved_items().get(self.saved_selected).cloned() {
                    match &item {
                        SavedItem::Folder { name, .. } => {
                            self.status = format!("Удалить папку '{}'? (y/n)", name)
                        }
                        SavedItem::Track { track, .. } => {
                            self.status = format!("Удалить трек '{}'? (y/n)", track.title)
                        }
                    }
                    self.confirm_delete_bookmark = Some(item);
                }
            }
            KeyCode::Backspace if self.focus == Focus::Saved => {
                if !self.saved_path.is_empty() {
                    self.saved_path.pop();
                    self.saved_selected = 0;
                }
            }

            KeyCode::Char('r') if self.focus == Focus::Local => {
                if let Some(LocalItem::File(t)) = self.local_items.get(self.local_selected) {
                    self.mode = Mode::RenamingFile;
                    self.file_to_rename = Some(PathBuf::from(t.local_path.as_ref().unwrap()));
                    self.input = t.title.clone();
                }
            }

            KeyCode::Char('M') if self.focus == Focus::Local => {
                if let Some(LocalItem::File(t)) = self.local_items.get(self.local_selected) {
                    if let Some(path_str) = &t.local_path {
                        self.picker.items.clear();
                        self.picker.items.push(super::state::PickerItem {
                            display_name: "[+] Текущая папка".into(),
                            bookmark_path: None,
                            local_path: Some(self.current_dir.clone()),
                        });
                        Self::collect_local_folders_for_picker(&self.current_dir, &mut self.picker.items);
                        
                        self.picker.action = Some(super::state::PickerAction::MoveLocalFile {
                            source_path: std::path::PathBuf::from(path_str),
                        });
                        self.picker.open = true;
                        self.picker.selected = 0;
                    }
                }
            }

            KeyCode::Char('d') if self.focus == Focus::Local => {
                if let Some(item) = self.local_items.get(self.local_selected) {
                    match item {
                        LocalItem::File(t) => {
                            self.confirm_delete =
                                Some(PathBuf::from(t.local_path.as_ref().unwrap()));
                            self.status = "Удалить файл? (y/n)".into();
                        }
                        LocalItem::Dir(p) => {
                            self.confirm_delete = Some(p.clone());
                            self.status = "Удалить папку и всё содержимое? (y/n)".into();
                        }
                    }
                }
            }
            KeyCode::Char('f') if self.focus == Focus::Local => {
                self.mode = Mode::FilteringLocal;
                self.local_filter.clear();
                self.refresh_local();
                self.status = "Фильтр файлов...".into();
            }
            KeyCode::Backspace if self.focus == Focus::Local => {
                if let Some(parent) = self.current_dir.parent() {
                    self.current_dir = parent.to_path_buf();
                    self.refresh_local();
                }
            }

            // =================================================================
            // УРОВЕНЬ 5: ГЛОБАЛЬНЫЕ ГОРЯЧИЕ КЛАВИШИ (Работают всегда)
            // =================================================================

            KeyCode::Char('q') => {
                let _ = execute!(std::io::stdout(), SetTitle("Fishpot"));
                return Ok(true);
            }
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::F(5) => {
                self.refresh_local();
                self.status = "Обновлено".into();
            }

            KeyCode::Char('1') => {
                self.show_local = !self.show_local;
                self.ensure_focus_visible();
            }
            KeyCode::Char('2') => {
                self.show_results = !self.show_results;
                self.ensure_focus_visible();
            }
            KeyCode::Char('3') => {
                self.show_saved = !self.show_saved;
                self.ensure_focus_visible();
            }

            KeyCode::Char('4') => {
                self.show_recommendations = !self.show_recommendations;
                self.ensure_focus_visible();
                if self.show_recommendations
                    && self.recommendations.items.is_empty()
                    && !self.recommendations.loading
                {
                    self.start_recommendation_fetch();
                }
            }

            KeyCode::Char('y') => {
                self.recommendations.source_picker_open = true;
                let modes = RecommendationMode::all();
                self.recommendations.source_picker_selected = modes
                    .iter()
                    .position(|&m| m == self.recommendations.mode)
                    .unwrap_or(0);
            }

        
            KeyCode::Char('/') => {
                self.mode = Mode::Searching;
                self.input.clear();
            }
            KeyCode::Char('s') => {
                self.mode = Mode::Seeking;
                self.input.clear();
            }
            KeyCode::Char('i') => {
                self.mode = Mode::Importing;
                self.input.clear();
            }
            KeyCode::Char('m') => {
                self.mode = Mode::CreatingDir;
                self.input.clear();
            }

            KeyCode::Tab => {
                self.focus = self
                    .focus
                    .next(self.show_results, self.show_local, self.show_saved,self.show_recommendations)
            }
            KeyCode::Char(' ') => {
                    if let Some(mpv) = &self.mpv {
                    let new_pause = !self.paused;
                    let _ = mpv.set_pause(new_pause);
                    if let Some(tx) = &self.mpris_update_tx {
                        let _ = tx.send(mpris::MprisUpdate::Status(!new_pause));
                    }
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if let Some(mpv) = &self.mpv {
                    let _ = mpv.seek_rel(-5);
                }
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if let Some(mpv) = &self.mpv {
                    let _ = mpv.seek_rel(5);
                }
            }
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.volume = (self.volume + 5).min(150);
                if let Some(mpv) = &self.mpv {
                    let _ = mpv.set_volume(self.volume);
                }
            }
            KeyCode::Char('-') => {
                self.volume = (self.volume - 5).max(0);
                if let Some(mpv) = &self.mpv {
                    let _ = mpv.set_volume(self.volume);
                }
            }
            KeyCode::Char('n') => self.play_next()?,

            KeyCode::Char('r') => {
                self.shuffle = !self.shuffle;
                self.set_temp_status(&format!("Shuffle: {}", self.shuffle),3);
            }
            KeyCode::Char('R') => {
                self.repeat_mode = match self.repeat_mode {
                    RepeatMode::None => RepeatMode::All,
                    RepeatMode::All => RepeatMode::One,
                    RepeatMode::One => RepeatMode::None,
                };
            }

            KeyCode::Char('T') => {
                self.show_lyrics = !self.show_lyrics;
                self.lyrics_scroll = None;
            }

            KeyCode::Char('t') => {
                self.mode = Mode::SleepTimer;
                self.input.clear();
            }

            KeyCode::Char('*') => {
                let track = if let Some(t) = self.current.clone() { 
                    Some(t) 
                } else {
                    match self.focus {
                        Focus::Results => self.results.get(self.selected).cloned(),
                        Focus::Recommendations => self.recommendations.items.get(self.recommendations.selected).map(|r| r.track.clone()),
                        _ => None,
                    }
                };

                if let Some(t) = track {
                    let fav_idx = self.saved_tree.folders.iter().position(|f| f.name == "⭐ Избранное").unwrap_or(0);
                    let fav_folder = &mut self.saved_tree.folders[fav_idx];
                    
                    if let Some(pos) = fav_folder.tracks.iter().position(|x| x.id == t.id) {
                        fav_folder.tracks.remove(pos);
                        self.set_temp_status("Удалено из Избранного",5);
                    } else {
                        fav_folder.tracks.push(t);
                        self.set_temp_status("Добавлено в Избранное",5);
                    }
                    self.save_bookmarks();
                } else {
                    self.set_temp_status("Нет трека для Избранного",5);
                }
            }
            
            KeyCode::Char('e') => {
                self.queue_window_open = true;
                self.queue_selected = 0;
            }

            KeyCode::Char('f') | KeyCode::Char('F') => {
                self.fullscreen_viz = !self.fullscreen_viz;
                self.set_temp_status(&format!("Полный экран: {}", self.fullscreen_viz),5);
            }

            KeyCode::Char('V') => {
                self.viz_mode = (self.viz_mode + 1) % 17;
                self.set_temp_status(&format!("Визуализация: {}", self.viz_mode),1);
            }

            KeyCode::Char('a') => {
                let mut track_to_save = None;

                if self.focus == Focus::Results {
                    track_to_save = self.results.get(self.selected).cloned();
                } 

                else if self.focus == Focus::Recommendations {
                    track_to_save = self.recommendations.items.get(self.recommendations.selected).map(|r| r.track.clone());
                }
                else if self.focus == Focus::Saved {
                    if let Some(super::state::SavedItem::Track { track, .. }) = self.get_saved_items().get(self.saved_selected) {
                        track_to_save = Some(track.clone());
                    }
                }
                else if self.focus == Focus::Local {
                    if let Some(super::state::LocalItem::File(t)) = self.local_items.get(self.local_selected) {
                        track_to_save = Some(t.clone());
                    }
                }

                if track_to_save.is_none() {
                    track_to_save = self.current.clone();
                }

                if let Some(t) = track_to_save {
                    self.picker.items.clear();
                    let mut items = Vec::new();
                    Self::collect_folders_for_picker(&self.saved_tree, &mut items, Vec::new(), "");
                    self.picker.items = items;
                    
                    self.picker.action = Some(super::state::PickerAction::SaveBookmark { track: t });
                    self.picker.open = true;
                    self.picker.selected = 0;
                } else {
                    self.set_temp_status("Нечего добавлять",5);
                }
            }
            
            KeyCode::Char('Z') => {

                let track = match self.focus {
                    Focus::Results => self.results.get(self.selected).cloned(),

                    Focus::Local => match self.local_items.get(self.local_selected) {
                        Some(LocalItem::File(t)) => Some(t.clone()),
                        _ => None,
                    },

                    Focus::Saved => match self.get_saved_items().get(self.saved_selected) {
                        Some(SavedItem::Track { track, .. }) => Some(track.clone()),
                        _ => None,
                    },

                    Focus::Recommendations => self.recommendations
                        .items
                        .get(self.recommendations.selected)
                        .map(|r| r.track.clone()),
                };

                if let Some(track) = track {
                    if self.queue.iter().any(|t| t.id == track.id) {
                        self.set_temp_status("Трек уже находится в очереди", 3);
                    } else {
                        self.queue_play_next(track);
                    }
                }
            }

            KeyCode::Char('g') => {
                let selected_track = match self.focus {
                    Focus::Results => self.results.get(self.selected).cloned(),
                    Focus::Local => match self.local_items.get(self.local_selected) {
                        Some(LocalItem::File(t)) => Some(t.clone()),
                        _ => None,
                    },
                    Focus::Saved => match self.get_saved_items().get(self.saved_selected) {
                        Some(SavedItem::Track { track, .. }) => Some(track.clone()),
                        _ => None,
                    },
                    Focus::Recommendations => self.recommendations.items.get(self.recommendations.selected).map(|r| r.track.clone()),
                };

                if let Some(track) = selected_track {
                    let source = match self.focus {
                        Focus::Results => match self.search_source {
                            SearchSource::YouTube => PlaybackSource::YouTube,
                            SearchSource::SoundCloud => PlaybackSource::SoundCloud,
                        },
                        Focus::Local => PlaybackSource::Local,
                        Focus::Saved => PlaybackSource::Bookmarks,
                        Focus::Recommendations => PlaybackSource::Recommendations,
                    };

                    let _ = self.play_track_from(track, source);

                    self.radio_mode = true;
                    self.playback_source = PlaybackSource::Radio;

                    self.set_temp_status("Радио: ON (от выделенного)", 5);
                }
            }

            KeyCode::Char('I') => {
                self.radio_mode = !self.radio_mode;
                self.set_temp_status(&format!("Радио-режим: {}", self.radio_mode),5);
                self.radio_rx = None; 
            }

            KeyCode::Char('D') => {
                if self.download_rx.is_none() {
                    let to_dl = match self.focus {
                        Focus::Results => self.results.get(self.selected).cloned(),
                        Focus::Saved => match self.get_saved_items().get(self.saved_selected) {
                            Some(SavedItem::Track { track, .. }) => Some(track.clone()),
                            _ => None,
                        },
                        Focus::Local => self.current.clone(),
                        Focus::Recommendations => self.recommendations.items.get(self.recommendations.selected).map(|r| r.track.clone()),
                    };
                    if let Some(t) = to_dl {
                        if t.local_path.is_none() {
                            self.picker.items.clear();
                            self.picker.items.push(super::state::PickerItem {
                                display_name: format!("[+] Текущая папка ({})", self.current_dir.file_name().unwrap_or_default().to_string_lossy()),
                                bookmark_path: None,
                                local_path: Some(self.current_dir.clone()),
                            });
                            Self::collect_local_folders_for_picker(&self.current_dir, &mut self.picker.items);
                            
                            self.picker.action = Some(super::state::PickerAction::Download { track: t });
                            self.picker.open = true;
                            self.picker.selected = 0;
                        } else {
                            self.set_temp_status("Уже скачано",5);
                        }
                    }
                }
            }

            KeyCode::Char('S') => {
                self.stats_window_open = !self.stats_window_open;
            }

            KeyCode::Char('[') => {
                let idx = match self.focus {
                    Focus::Local => 0,
                    Focus::Results => 1,
                    Focus::Saved => 2,
                    Focus::Recommendations => 3,
                };
                if self.config.panel_weights[idx] > 15 {
                    self.config.panel_weights[idx] -= 5;
                    self.config.save(); 
                }
            }

            KeyCode::Char(']') => {
                let idx = match self.focus {
                    Focus::Local => 0,
                    Focus::Results => 1,
                    Focus::Saved => 2,
                    Focus::Recommendations => 3,
                };
                if self.config.panel_weights[idx] < 60 {
                    self.config.panel_weights[idx] += 5;
                    self.config.save(); 
                }
            }

            KeyCode::Char('z') => {
                let track = match self.focus {
                    Focus::Results => self.results.get(self.selected).cloned(),

                    Focus::Local => match self.local_items.get(self.local_selected) {
                        Some(LocalItem::File(t)) => Some(t.clone()),
                        _ => None,
                    },

                    Focus::Saved => match self.get_saved_items().get(self.saved_selected) {
                        Some(SavedItem::Track { track, .. }) => Some(track.clone()),
                        _ => None,
                    },

                    Focus::Recommendations => self.recommendations
                        .items
                        .get(self.recommendations.selected)
                        .map(|r| r.track.clone()),
                };

                if let Some(track) = track {
                    if self.queue.iter().any(|t| t.id == track.id) {
                        self.queue.retain(|t| t.id != track.id);
                        self.set_temp_status(
                            &format!("Удалено из очереди: {}", track.title),
                            3,
                        );
                    } else {
                        self.queue_add(track);
                    }
                }
            }

            // Если ничего не подошло — передаем в функцию навигации по спискам
            _ => self.handle_list(code)?,
        }
        Ok(false)
    }
    
    pub fn handle_mouse(&mut self, mouse: crossterm::event::MouseEvent) {
        use crossterm::event::{MouseEventKind, MouseButton};
        
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let pos = ratatui::layout::Position::new(mouse.column, mouse.row);
                
                if self.show_local && self.layout_rects[0].contains(pos) {
                    self.focus = Focus::Local;
                    let idx = (mouse.row.saturating_sub(self.layout_rects[0].y + 1)) as usize;
                    if idx < self.local_items.len() {
                        self.local_selected = idx;
                        let _ = self.handle_list(KeyCode::Enter);
                    }
                } else if self.show_results && self.layout_rects[1].contains(pos) {
                    self.focus = Focus::Results;
                    let idx = (mouse.row.saturating_sub(self.layout_rects[1].y + 1)) as usize;
                    if idx < self.results.len() {
                        self.selected = idx;
                        let _ = self.handle_list(KeyCode::Enter);
                    }
                } else if self.show_saved && self.layout_rects[2].contains(pos) {
                    self.focus = Focus::Saved;
                    let items = self.get_saved_items();
                    let idx = (mouse.row.saturating_sub(self.layout_rects[2].y + 1)) as usize;
                    if idx < items.len() {
                        self.saved_selected = idx;
                        let _ = self.handle_list(KeyCode::Enter);
                    }
                } else if self.show_recommendations && self.layout_rects[3].contains(pos) {
                    self.focus = Focus::Recommendations;
                    let idx = (mouse.row.saturating_sub(self.layout_rects[3].y + 1)) as usize;
                    if idx < self.recommendations.items.len() {
                        self.recommendations.selected = idx;
                        let _ = self.handle_list(KeyCode::Enter);
                    }
                }
            }
            MouseEventKind::ScrollUp => { let _ = self.handle_list(KeyCode::Up); }
            MouseEventKind::ScrollDown => { let _ = self.handle_list(KeyCode::Down); }
            _ => {}
        }
    }
    
    pub fn handle_list(&mut self, code: KeyCode) -> io::Result<()> {
        match code {
            KeyCode::Down | KeyCode::Char('j') => match self.focus {
                Focus::Results => {
                    if !self.results.is_empty() {
                        self.selected = (self.selected + 1) % self.results.len();
                    }
                }
                Focus::Local => {
                    if !self.local_items.is_empty() {
                        self.local_selected = (self.local_selected + 1) % self.local_items.len();
                    }
                }
                Focus::Saved => {
                    let n = self.get_saved_items().len();
                    if n > 0 {
                        self.saved_selected = (self.saved_selected + 1) % n;
                    }
                }

                Focus::Recommendations => {
                    let n = self.recommendations.items.len();
                    if n > 0 {
                        self.recommendations.selected = (self.recommendations.selected + 1) % n;
                    }
                }

            },
            KeyCode::Up | KeyCode::Char('k') => match self.focus {
                Focus::Results => self.selected = self.selected.saturating_sub(1),
                Focus::Local => self.local_selected = self.local_selected.saturating_sub(1),
                Focus::Saved => self.saved_selected = self.saved_selected.saturating_sub(1),
                Focus::Recommendations => { self.recommendations.selected = self.recommendations.selected.saturating_sub(1) }
            },
            KeyCode::Enter => match self.focus {
                Focus::Results => {
                    if let Some(track) = self.results.get(self.selected).cloned() {
                        let source = match self.search_source {
                            SearchSource::YouTube => PlaybackSource::YouTube,
                            SearchSource::SoundCloud => PlaybackSource::SoundCloud,
                        };

                        self.play_track_from(track, source)?;
                    }
                }

                Focus::Local => {
                    if let Some(item) = self.local_items.get(self.local_selected) {
                        match item {
                            LocalItem::Dir(path) => {
                                self.current_dir = path.clone();
                                self.refresh_local();
                            }

                            LocalItem::File(track) => {
                                self.play_track_from(
                                    track.clone(),
                                    PlaybackSource::Local,
                                )?;
                            }
                        }
                    }
                }

                Focus::Saved => {
                    if let Some(item) = self.get_saved_items()
                        .get(self.saved_selected)
                        .cloned()
                    {
                        match item {
                            SavedItem::Folder { index, .. } => {
                                self.saved_path.push(index);
                                self.saved_selected = 0;
                            }

                            SavedItem::Track { track, .. } => {
                                self.play_track_from(
                                    track,
                                    PlaybackSource::Bookmarks,
                                )?;
                            }
                        }
                    }
                }

                Focus::Recommendations => {
                    if let Some(rec) = self.recommendations.items
                        .get(self.recommendations.selected)
                        .cloned()
                    {
                        self.play_track_from(
                            rec.track,
                            PlaybackSource::Recommendations,
                        )?;
                    }
                }
            },
            _ => {}
        }
        Ok(())
    }

    pub fn ensure_focus_visible(&mut self) {
        let is_visible = match self.focus {
            Focus::Results => self.show_results,
            Focus::Local => self.show_local,
            Focus::Saved => self.show_saved,
            Focus::Recommendations => self.show_recommendations,
        };
        if !is_visible {
            for f in [
                Focus::Results,
                Focus::Local,
                Focus::Saved,
                Focus::Recommendations,
            ] {
                let visible = match f {
                    Focus::Results => self.show_results,
                    Focus::Local => self.show_local,
                    Focus::Saved => self.show_saved,
                    Focus::Recommendations => self.show_recommendations,
                };
                if visible {
                    self.focus = f;
                    return;
                }
            }
        }
    }
}

pub fn parse_time(input: &str) -> Option<f64> {
        let parts: Vec<&str> = input.split(':').collect();
        match parts.len() {
            1 => parts[0].parse::<f64>().ok(),
            2 => Some(parts[0].parse::<f64>().ok()? * 60.0 + parts[1].parse::<f64>().ok()?),
            _ => None,
        }
    }