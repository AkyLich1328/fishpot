pub mod ambient;
pub mod input;
pub mod library;
pub mod playback;
pub mod state;
pub use state::*; 
use std::{fs, io, path::PathBuf, process::Command, sync::mpsc, time::Duration};
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::{backend::Backend, Terminal};
use crate::{
    config::AppConfig, 
    services::{mpv::Mpv, recommend::RecommendationsState, ytdlp::Track, mpris,translator::translate_lyrics}, 
    ui
};

pub struct App {
    // 1. Интерфейс
    pub mode: Mode,
    pub focus: Focus,
    pub input: String,
    pub status: String,
    pub show_help: bool,
    pub tick: usize,
    pub show_results: bool,
    pub show_local: bool,
    pub show_saved: bool,
    pub show_recommendations: bool,
    pub fullscreen_viz: bool,
    pub stats_window_open: bool,

    // 2. Воспроизведение
    pub current: Option<Track>,
    pub paused: bool,
    pub playback_source: PlaybackSource,
    pub volume: i64,
    pub time_pos: f64,
    pub duration: f64,
    pub repeat_mode: RepeatMode,
    pub shuffle: bool,
    pub last_eof: bool,
    pub mpv: Option<Mpv>,
    pub radio_mode: bool,
    pub radio_rx: Option<mpsc::Receiver<Option<Track>>>,
    pub consecutive_errors: usize,
    pub queue: std::collections::VecDeque<Track>,
    pub retry_count: u32,
    pub track_started_at: Option<std::time::Instant>,

    // 3. Поиск и локальные файлы
    pub results: Vec<Track>,
    pub selected: usize,
    pub current_dir: PathBuf,
    pub local_items: Vec<LocalItem>,
    pub local_selected: usize,
    pub local_filter: String,
    pub file_to_rename: Option<PathBuf>,
    pub confirm_delete: Option<PathBuf>,

    // 4. Закладки
    pub saved_tree: BookmarkFolder,
    pub saved_path: Vec<usize>,
    pub saved_selected: usize,
    pub saved_file_path: PathBuf,
    pub bookmark_index_to_rename: Option<usize>,
    pub bookmark_track_index_to_rename: Option<usize>,
    pub confirm_delete_bookmark: Option<SavedItem>,

    // 5. Рекомендации и Черный список
    pub recommendations: RecommendationsState,
    pub blacklist: std::collections::HashSet<String>,
    pub blacklist_file: PathBuf,

    // 6. Текст песни
    pub show_lyrics: bool,
    pub lyrics_data: Option<Vec<(f64, String)>>,
    pub lyrics_scroll: Option<u16>,
    pub lyrics_rx: Option<mpsc::Receiver<Vec<(f64, String)>>>,

    // 7. Визуализатор
    pub viz_mode: usize,
    pub viz_time: f64,
    pub audio_data: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    pub ambient_effect: bool,
    pub ambient_particles: Vec<Particle>,

    // 8. Каналы фоновых задач
    pub search_rx: Option<mpsc::Receiver<Result<Vec<Track>, String>>>,
    pub import_rx: Option<mpsc::Receiver<crate::services::ytdlp::DownloadEvent>>,
    pub download_rx: Option<(String, mpsc::Receiver<crate::services::ytdlp::DownloadEvent>)>,
    pub download_percent: Option<f64>,

    // 9. MPRIS и конфиг
    pub mpris_control_rx: Option<mpsc::Receiver<mpris::MprisControl>>,
    pub mpris_update_tx: Option<mpsc::Sender<mpris::MprisUpdate>>,
    pub layout_rects: [ratatui::layout::Rect; 5],
    pub config: AppConfig,
    pub history: Vec<Track>,
    pub history_file: PathBuf,

    // 10. Куда сохранять файл
    pub picker: crate::app::state::FolderPicker,
    //
    pub sleep_timer: Option<std::time::Instant>,
    // 11. Избранное
    pub resume_file: PathBuf,
    pub pending_seek: Option<f64>,

    pub status_clear_at: Option<(std::time::Instant, String)>,
    pub translation: TranslationState,
    pub search_source: SearchSource,
    pub queue_window_open: bool,
    pub queue_selected: usize,
    pub no_progress_since: Option<std::time::Instant>,

    pub cover_state: CoverState,
    pub cover_image: Option<image::DynamicImage>,
    pub cover_rx: Option<std::sync::mpsc::Receiver<Option<image::DynamicImage>>>,
}

impl App {
    pub fn new(initial_files: Vec<PathBuf>) -> Self {
        let config = AppConfig::load();
        let ambient_effect = config.ambient_effect;
        let mpv = Mpv::new(config.crossfade_duration).ok();

        let mut current_dir = PathBuf::from(&config.download_dir);
        let mut initial_play: Option<PathBuf> = None;
        
        if let Some(first) = initial_files.first() {
            if first.is_dir() { current_dir = first.clone(); } 
            else if first.is_file() {
                if let Some(parent) = first.parent() { current_dir = parent.to_path_buf(); }
                initial_play = Some(first.clone());
            }
        }
        fs::create_dir_all(&current_dir).unwrap_or_default();
        
        // Cava
        let audio_data = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let audio_clone = std::sync::Arc::clone(&audio_data);
        std::thread::spawn(move || {
            let conf = "[general]\nbars = 32\n[output]\nmethod = raw\nraw_target = /dev/stdout\ndata_format = binary\nbar_delimiter = 0\n";
            let _ = fs::write("/tmp/cava_fishpot.conf", conf);
            if let Ok(mut child) = Command::new("cava").arg("-p").arg("/tmp/cava_fishpot.conf")
                .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn() {
                let mut out = child.stdout.take().unwrap();
                let mut buf = [0u8; 32];
                loop {
                    use std::io::Read;
                    if out.read_exact(&mut buf).is_ok() {
                        let mut d = audio_clone.lock().unwrap();
                        d.clear(); d.extend_from_slice(&buf);
                    } else { break; }
                }
            }
        });

        // Загрузка данных
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let config_dir = home.join(".config").join("fishpot");
        
        let saved_file_path = config_dir.join("bookmarks.json");
        let saved_tree = fs::read_to_string(&saved_file_path).ok().and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| BookmarkFolder { name: "Root".to_string(), folders: Vec::new(), tracks: Vec::new() });
        
        let history_file = config_dir.join("history.json");
        let history = fs::read_to_string(&history_file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();

        let blacklist_file = config_dir.join("blacklist.json");
        let blacklist = fs::read_to_string(&blacklist_file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        
        let (mpris_rx, mpris_tx) = crate::services::mpris::spawn_mpris();

        let mut app_saved_tree = saved_tree;
        if !app_saved_tree.folders.iter().any(|f| f.name == ".:Избранное:.") {
            app_saved_tree.folders.insert(0, BookmarkFolder {
                name: ".:Избранное:.".into(),
                folders: Vec::new(),
                tracks: Vec::new(),
            });
        }

        let resume_file = home.join(".config").join("fishpot").join("resume.json");
        let resume_data: Option<(Track, f64)> = fs::read_to_string(&resume_file)
            .ok().and_then(|s| serde_json::from_str(&s).ok());
        let mut app = Self {
            mode: Mode::Normal, focus: Focus::Local, input: String::new(), status: "Ready".into(),
            show_help: false, tick: 0, show_results: true, show_local: true, show_saved: true,
            show_recommendations: true, fullscreen_viz: false, stats_window_open: false,playback_source: PlaybackSource::None,

            current: None, paused: false, volume: config.default_volume, time_pos: 0.0, duration: 0.0,
            repeat_mode: RepeatMode::None, shuffle: false, last_eof: false, mpv,
            radio_mode: false, radio_rx: None, consecutive_errors: 0, queue: std::collections::VecDeque::new(),
            retry_count: 0,
            results: Vec::new(), selected: 0,
            current_dir, local_items: Vec::new(), local_selected: 0, local_filter: String::new(),
            file_to_rename: None, confirm_delete: None,
            
            saved_tree: app_saved_tree, saved_path: Vec::new(), saved_selected: 0, saved_file_path,
            bookmark_index_to_rename: None, confirm_delete_bookmark: None,
            
            recommendations: RecommendationsState::default(), blacklist, blacklist_file, bookmark_track_index_to_rename: None,
            
            show_lyrics: false, lyrics_data: None, lyrics_scroll: None, lyrics_rx: None,
            
            viz_mode: config.viz_mode, viz_time: 0.0, audio_data, ambient_effect, ambient_particles: Vec::new(),
            
            search_rx: None, import_rx: None, download_rx: None, download_percent: None,no_progress_since: None,
            
            mpris_control_rx: Some(mpris_rx), mpris_update_tx: Some(mpris_tx),
            layout_rects: [ratatui::layout::Rect::default(); 5], config, history, history_file,

            picker: crate::app::state::FolderPicker {
                open: false,
                action: None,
                selected: 0,
                items: Vec::new(),
            },

            sleep_timer: None,resume_file, pending_seek:None, status_clear_at: None,translation: TranslationState::default(),
            search_source: SearchSource::YouTube,
            queue_window_open: false, queue_selected: 0,

            cover_state: CoverState::None,
            cover_image: None,
            cover_rx: None,track_started_at: None,
        };
        
        app.refresh_local();

        if let Some(ref path) = initial_play {
            let title = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let track = Track {
                id: title.clone(),
                title,
                duration: Some(0.0),
                local_path: Some(path.to_string_lossy().to_string()),
                artist: None,
                source: None,
                thumbnail_url: None,
            };
            let _ = app.play_track_from(track, PlaybackSource::External);
        }
        if let Some(mpv) = &app.mpv { let _ = mpv.set_volume(app.volume); }

        let mut seeds = Vec::new();
        Self::collect_bookmark_seeds(&app.saved_tree, &mut seeds);
        if !seeds.is_empty() { app.start_recommendation_fetch(); }

        if let Some((track, pos)) = resume_data {
            if initial_play.is_none() {
                let _ = app.play_track(track);
                app.pending_seek = Some(pos);
                if let Some(mpv) = &app.mpv { let _ = mpv.set_pause(true); } // Ставим на паузу
                app.status = format!("Продолжение с {}:{:02}", (pos / 60.0) as u64, (pos % 60.0) as u64);
            }
        }

        app
    }

    pub fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()> {
        loop {
            self.tick += 1;
            
            let stalled = self.current.is_some()
                && !self.paused
                && !self.last_eof
                && self.time_pos < 0.3
                && self.track_started_at
                    .map(|t| t.elapsed().as_secs_f64() > 5.0)   // grace-период 5 сек
                    .unwrap_or(false);

            if stalled {
                let start = *self.no_progress_since
                    .get_or_insert_with(std::time::Instant::now);

                let timeout = if self.duration > 0.5 { 20.0 } else { 30.0 };

                if start.elapsed().as_secs_f64() > timeout {
                    self.no_progress_since = None;
                    self.retry_count += 1;

                    if self.retry_count >= 5 {
                        self.retry_count = 0;
                        self.consecutive_errors += 1;
                        if self.consecutive_errors >= 5 {
                            self.radio_mode = false;
                            self.consecutive_errors = 0;
                            self.set_temp_status("Слишком много зависаний, стоп", 5);
                            if let Some(mpv) = &self.mpv { let _ = mpv.set_pause(true); }
                            continue;
                        }
                        self.set_temp_status("Завис 5 раз, пропускаю", 4);
                        self.handle_track_end();
                    } else {
                        if let Some(track) = self.current.clone() {
                            self.set_temp_status(
                                &format!("Зависло. Повтор {}/5...", self.retry_count), 3);
                            let _ = self.play_track(track);
                        }
                    }
                    continue;
                }
            } else {
                self.no_progress_since = None;
            }

            if let Some(mpv) = &self.mpv {
                let s = mpv.status.lock().unwrap();
                self.time_pos = s.time_pos;
                self.duration = s.duration;
                self.paused = s.paused;

                if s.error_occurred {
                    drop(s);
                    if let Some(mpv) = &self.mpv {
                        let mut s = mpv.status.lock().unwrap();
                        s.error_occurred = false;
                        s.eof_reached = false;
                    }

                    self.retry_count += 1;

                    if self.retry_count >= 5 {
                        self.retry_count = 0;
                        self.consecutive_errors += 1;

                        if self.consecutive_errors >= 5 {
                            self.radio_mode = false;
                            self.consecutive_errors = 0;
                            self.set_temp_status("Слишком много ошибок подряд, стоп", 5);
                            if let Some(mpv) = &self.mpv { let _ = mpv.set_pause(true); }
                            continue;
                        }

                        self.set_temp_status("Трек недоступен, пропускаю", 4);
                        self.handle_track_end();
                    } else {
                        if let Some(track) = self.current.clone() {
                            self.set_temp_status(
                                &format!("Ошибка. Повтор {}/5...", self.retry_count), 3);
                            let _ = self.play_track(track);
                        }
                    }
                    continue;
                }

                // Отложенный seek после загрузки трека
                if let Some(pos) = self.pending_seek {
                    if self.duration > 0.0 { // mpv загрузил трек
                        if let Some(mpv) = &self.mpv { let _ = mpv.seek(pos); }
                        self.pending_seek = None;
                    }
                }

                let is_ended = {
                    let flag_ended = s.track_ended || s.eof_reached;
                    let time_ended = self.duration > 0.0 && self.time_pos >= self.duration - 0.5;
                    // 1 сек grace-периода после старта трека — чтобы не среагировать
                    // на "хвост" старого end-file, прилетевший после play_track.
                    let after_grace = self.track_started_at
                        .map(|t| t.elapsed().as_secs_f64() > 1.0)
                        .unwrap_or(true);
                    (flag_ended && after_grace) || (!self.paused && time_ended)
                };

                if is_ended && !self.last_eof && (!self.paused || s.track_ended) {
                    drop(s);
                    self.handle_track_end();
                } else if !is_ended {
                    self.last_eof = false;
                }

            }

            if self.time_pos > 1.0 && !self.paused && self.duration > 1.0 {
                self.retry_count = 0;
                self.consecutive_errors = 0;
            }

            if !self.paused && self.current.is_some() { self.viz_time += 0.05; }
            if self.ambient_effect && !self.fullscreen_viz { self.update_ambient(); }

            // Поиск
           if let Some(rx) = &self.search_rx {
                match rx.try_recv() {
                    Ok(res) => {
                        match res {
                            Ok(r) => {
                                self.results = r;
                                self.selected = 0;
                                self.set_temp_status(&format!("Найдено: {}", self.results.len()), 5);
                            }
                            Err(e) => self.set_temp_status(&e, 5),
                        }
                        self.search_rx = None;
                        self.mode = Mode::Normal;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.search_rx = None;
                        self.mode = Mode::Normal;
                        self.set_temp_status("Поиск прерван", 5);
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }

            // Импорт/Скачивание
            let mut pending_import_events = Vec::new();
            let mut import_disconnected = false;
            if let Some(rx) = &self.import_rx {
                loop {
                    match rx.try_recv() {
                        Ok(ev) => pending_import_events.push(ev),
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            import_disconnected = true;
                            break;
                        }
                    }
                }
            }
            for ev in pending_import_events {
                self.handle_download_event(ev, true);
                if self.import_rx.is_none() { break; }
            }
            if import_disconnected && self.import_rx.is_some() {
                self.import_rx = None;
                self.download_percent = None;
                self.set_temp_status("Импорт плейлиста прерван", 5);
            }
            
            let mut pending_download_events = Vec::new();
            let mut download_disconnected = false;
            if let Some((_id, rx)) = &self.download_rx {
                loop {
                    match rx.try_recv() {
                        Ok(ev) => pending_download_events.push(ev),
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            download_disconnected = true;
                            break;
                        }
                    }
                }
            }
            for ev in pending_download_events {
                self.handle_download_event(ev, false);
                if self.download_rx.is_none() { break; }
            }
            if download_disconnected && self.download_rx.is_some() {
                self.download_rx = None;
                self.download_percent = None;
                self.set_temp_status("Загрузка прервана", 5);
            }

            // Текст
            if let Some(rx) = &self.lyrics_rx {
                if let Ok(data) = rx.try_recv() { self.lyrics_data = Some(data); self.lyrics_rx = None; }
            }

            // Обложка
            if let Some(rx) = &self.cover_rx {
                if let Ok(result) = rx.try_recv() {
                    self.cover_rx = None;
                    match result {
                        Some(img) => {
                            self.cover_image = Some(img);
                            self.cover_state = CoverState::Loaded;
                        }
                        None => {
                            self.cover_state = CoverState::Failed;
                        }
                    }
                }
            }

            // Обработка перевода текста
            if let Some(rx) = &self.translation.rx {
                if let Ok(result) = rx.try_recv() {
                    self.translation.loading = false;
                    self.translation.rx = None;
                    match result {
                        Ok(translated) => {
                            self.translation.translated = Some(translated);
                            self.set_temp_status("Перевод готов", 5);
                        }
                        Err(e) => {
                            self.set_temp_status(&e, 5);
                        }
                    }
                }
            }

            // Радио
            if let Some(rx) = &self.radio_rx {
                match rx.try_recv() {
                    Ok(opt_track) => {
                        self.radio_rx = None;
                        if let Some(track) = opt_track {
                            let _ = self.play_track_from(
                                track,
                                PlaybackSource::Radio,
                            );
                        }
                        else { self.set_temp_status("Радио: не удалось найти трек",5); }
                    }
                    Err(mpsc::TryRecvError::Disconnected) => { self.radio_rx = None; self.set_temp_status("Радио: ошибка поиска (поток упал)",5); }
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }

            // Рекомендации
            if let Some(rx) = &self.recommendations.rx {
                match rx.try_recv() {
                    Ok(Ok(items)) => {
                        self.recommendations.items = items; 
                        self.recommendations.genre_counts = crate::services::recommend::compute_genre_counts(&self.recommendations.items);
                        self.recommendations.selected = 0;
                        self.recommendations.loading = false;
                        self.recommendations.rx = None; 
                        self.recommendations.last_refresh = Some(std::time::Instant::now());
                        self.set_temp_status(&format!("Рекомендаций: {}", self.recommendations.items.len()),10);
                    }
                    Ok(Err(e)) => {
                        self.recommendations.loading = false;
                        self.recommendations.rx = None;
                        self.recommendations.genre_counts.clear();
                        self.set_temp_status(&format!("Рекомендации: {}", e), 5);
                    }
                    Err(mpsc::TryRecvError::Disconnected) => { self.recommendations.loading = false; self.recommendations.rx = None; self.set_temp_status("Поток рекомендаций упал",5); }
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }

            // MPRIS
            let mut mpris_cmds = Vec::new();
            if let Some(rx) = &self.mpris_control_rx { while let Ok(cmd) = rx.try_recv() { mpris_cmds.push(cmd); } }
            for cmd in mpris_cmds {
                match cmd {
                    mpris::MprisControl::PlayPause => { if let Some(mpv) = &self.mpv { let _ = mpv.set_pause(!self.paused); } }
                    mpris::MprisControl::Next => { let _ = self.play_next(); }
                    mpris::MprisControl::Prev => {}
                }
            }

            if let Some(end) = self.sleep_timer {
                if std::time::Instant::now() >= end {
                    if let Some(mpv) = &self.mpv { let _ = mpv.set_pause(true); }
                    self.sleep_timer = None;
                    self.set_temp_status("💤 Таймер сна завершен. Пауза", 5);
                }
            }

            // Автоочистка временного статуса
            let should_clear = if let Some((time, ref msg)) = self.status_clear_at {
                std::time::Instant::now() >= time && &self.status == msg
            } else {
                false
            };
            if should_clear {
                self.status = " ".into();
                self.status_clear_at = None;
            }

            terminal.draw(|f| ui::draw(f, self))?;

            if event::poll(Duration::from_millis(50))? {
                match event::read()? {
                    Event::Key(key) => { if key.kind == KeyEventKind::Press && self.handle_key(key.code)? { return Ok(()); } }
                    Event::Mouse(mouse) => { self.handle_mouse(mouse); }
                    _ => {}
                }
            }
        }
    }

    fn handle_download_event(&mut self, event: crate::services::ytdlp::DownloadEvent, is_import: bool) {
        match event {
            crate::services::ytdlp::DownloadEvent::Progress(pct) => { self.download_percent = Some(pct); }
            crate::services::ytdlp::DownloadEvent::Finished(msg) => {
                if is_import {
                    self.set_temp_status(&msg, 8);
                    notify_rust::Notification::new()
                        .summary("Готово")
                        .body(&msg)
                        .show()
                        .ok();
                } else {
                    self.set_temp_status(&format!("Скачано: {}", msg), 5);
                }
                self.refresh_local();
                if is_import { self.import_rx = None; } else { self.download_rx = None; }
                self.download_percent = None;
            }
            crate::services::ytdlp::DownloadEvent::Error(e) => {
                self.set_temp_status(&format!("Ошибка: {}", e),5);
                if is_import { self.import_rx = None; } else { self.download_rx = None; }
                self.download_percent = None;
            }
        }
    }

    /// Устанавливает статус, который автоматически исчезнет через secs.
    pub fn set_temp_status(&mut self, msg: &str, secs: u64) {
        self.status = msg.to_string();
        self.status_clear_at = Some((
            std::time::Instant::now() + std::time::Duration::from_secs(secs),
            msg.to_string(),
        ));
    }

    pub fn start_translation(&mut self, lang: TranslationLang) {
        let target_code = match lang {
            TranslationLang::Russian => "ru",
            TranslationLang::Ukrainian => "uk",
            TranslationLang::English => "en",
            TranslationLang::Original => {
                self.translation.lang = TranslationLang::Original;
                self.translation.translated = None;
                return;
            }
        };

        if let Some(lyrics) = &self.lyrics_data {
            let lyrics_clone = lyrics.clone();
            let target_clone = target_code.to_string();
            let (tx, rx) = std::sync::mpsc::channel();

            std::thread::spawn(move || {
                let result = translate_lyrics(&lyrics_clone, &target_clone);
                let _ = tx.send(result);
            });

            self.translation.lang = lang;
            self.translation.loading = true;
            self.translation.translated = None;
            self.translation.rx = Some(rx);
        } else {
            self.set_temp_status("Сначала загрузите текст песни",5);
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(t) = &self.current {
            if self.time_pos > 1.0 && self.time_pos < self.duration - 1.0 {
                let data = (t.clone(), self.time_pos);
                if let Ok(json) = serde_json::to_string(&data) {
                    let _ = fs::write(&self.resume_file, json);
                }
            } else {
                // Если трек только начался или закончился, удаляем старый файл
                let _ = fs::remove_file(&self.resume_file);
            }
        }
    }
}