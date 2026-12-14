use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::services::ytdlp::Track;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum RepeatMode { None, All, One }

#[derive(PartialEq, Clone, Copy)]
pub enum Mode {
    Normal, Searching, Seeking, Importing, CreatingDir, 
    FilteringLocal, RenamingFile, CreatingBookmarkFolder, RenamingBookmarkFolder,RenamingBookmarkTrack,
    SleepTimer,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Focus { Results, Local, Saved, Recommendations }

impl Focus {
    pub fn next(self, show_res: bool, show_loc: bool, show_sav: bool, show_rec: bool) -> Self {
        let mut current = self;
        for _ in 0..4 {
            current = match current {
                Focus::Local => Focus::Results, Focus::Results => Focus::Saved,
                Focus::Saved => Focus::Recommendations, Focus::Recommendations => Focus::Local,
            };
            let is_visible = match current {
                Focus::Results => show_res, Focus::Local => show_loc,
                Focus::Saved => show_sav, Focus::Recommendations => show_rec,
            };
            if is_visible { return current; }
        }
        self
    }
}

#[derive(Debug)]
pub enum LocalItem { Dir(PathBuf), File(Track) }

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BookmarkFolder {
    pub name: String,
    pub folders: Vec<BookmarkFolder>,
    pub tracks: Vec<Track>,
}

#[derive(Clone)]
pub enum SavedItem {
    Folder { index: usize, name: String },
    Track { index: usize, track: Track },
}

#[derive(Clone)]
pub struct Particle {
    pub x: f64, pub y: f64, pub vx: f64, pub vy: f64, pub life: f64,
    pub decay: f64, pub ch: char, pub phase: f64, pub hue: f64, pub is_heavy: bool,
}

impl Particle {
    pub fn spawn(bass: f64, mid: f64, treble: f64) -> Self {
        let r = || {
            use std::sync::atomic::{AtomicU64, Ordering};
            static STATE: AtomicU64 = AtomicU64::new(0x9E3779B97F4A7C15);
            let x = STATE.fetch_add(0x9E3779B97F4A7C15, Ordering::Relaxed);
            let x = x.wrapping_mul(0x9E3779B97F4A7C15) ^ (x >> 32);
            (x >> 11) as f64 / (1u64 << 53) as f64
        };
        let energy = (bass + mid + treble + 0.001) / 3.0;
        let is_heavy = bass > 0.5 || (bass > 0.35 && treble > 0.45);
        let is_light = energy < 0.45 && bass < 0.4;

        let (chars, speed_mult, decay, hue) = if is_heavy {
            (vec!['/', '\\', '|', '<', '>', 'X', 'x'], 3.5, 0.015, if r() > 0.5 { 0.85 + r() * 0.15 } else { 0.3 + r() * 0.1 })
        } else if is_light {
            (vec!['·', '°', '○', '✧', '⋆', '❀'], 0.2, 0.001, 0.5 + r() * 0.4)
        } else {
            (vec!['+', 'x', '*', '∙'], 1.0, 0.003, 0.7 + r() * 0.15)
        };

        Self {
            x: 1.0 + r() * 0.1, y: r(), vx: -((0.002 + bass * 0.01) * speed_mult), vy: (r() - 0.5) * 0.003,
            life: 1.0, decay, ch: chars[(r() * chars.len() as f64) as usize % chars.len()],
            phase: r() * std::f64::consts::PI * 2.0, hue, is_heavy,
        }
    }
}

#[derive(Clone)]
pub enum PickerAction {
    SaveBookmark { track: Track },
    Download { track: Track },
    MoveBookmark { track: Track, source_path: Vec<usize> },
    MoveLocalFile { source_path: std::path::PathBuf },
}

pub struct FolderPicker {
    pub open: bool,
    pub action: Option<PickerAction>,
    pub selected: usize,
    pub items: Vec<PickerItem>, // Список папок для вывода
}

pub struct PickerItem {
    pub display_name: String,
    pub bookmark_path: Option<Vec<usize>>, // Путь для закладок
    pub local_path: Option<std::path::PathBuf>, // Путь для скачивания
}

#[derive(Clone, Copy, PartialEq)]
pub enum TranslationLang {
    Original,
    Russian,
    Ukrainian,
    English,
}

pub struct TranslationState {
    pub lang: TranslationLang,
    pub translated: Option<Vec<(f64, String)>>,
    pub loading: bool,
    pub rx: Option<std::sync::mpsc::Receiver<Result<Vec<(f64, String)>, String>>>,
}

impl Default for TranslationState {
    fn default() -> Self {
        Self {
            lang: TranslationLang::Original,
            translated: None,
            loading: false,
            rx: None,
        }
    }
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum SearchSource {
    YouTube,
    SoundCloud,
}

impl SearchSource {
    pub fn next(self) -> Self {
        match self {
            Self::YouTube => Self::SoundCloud,
            Self::SoundCloud => Self::YouTube,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::YouTube => "YouTube",
            Self::SoundCloud => "SoundCloud",
        }
    }
}

/// Источник, из которого был запущен текущий трек
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaybackSource {
    /// Источник ещё не определён.
    #[default]
    None,

    /// Обычный поиск YouTube.
    YouTube,

    /// Поиск SoundCloud.
    SoundCloud,

    /// Локальные аудиофайлы.
    Local,

    /// Закладки пользователя.
    Bookmarks,

    /// Рекомендации.
    Recommendations,

    /// Очередь воспроизведения.
    Queue,

    /// Радио.
    Radio,

    /// Восстановленный или переданный извне трек.
    External,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum RecommendationMode {
    Bookmarks,
    History,
    CurrentTrack,
    Mixed,
}

impl RecommendationMode {
    pub fn all() -> &'static [Self] {
        &[Self::Bookmarks, Self::History, Self::CurrentTrack, Self::Mixed]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Bookmarks => "Закладки",
            Self::History => "История",
            Self::CurrentTrack => "Текущий трек",
            Self::Mixed => "Всё вместе",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Bookmarks => "4 случайных трека из закладок",
            Self::History => "6 случайных из последних 50 прослушанных",
            Self::CurrentTrack => "похожие на то, что играет сейчас",
            Self::Mixed => "микс из закладок и истории",
        }
    }
}

#[derive(Default)]
pub enum CoverState {
    #[default]
    None,     // трек не играет
    Loading,  // идёт загрузка
    Loaded,   // cover_image заполнен
    Failed,   // загрузка провалилась
}