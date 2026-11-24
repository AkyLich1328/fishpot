use std::{fs, sync::mpsc};
use crate::services::recommend;
use super::state::{BookmarkFolder, LocalItem, SavedItem,RecommendationMode};
use super::App;

impl App {
    pub fn refresh_local(&mut self) {
        self.local_items.clear();
        if let Ok(entries) = fs::read_dir(&self.current_dir) {
            let mut dirs = Vec::new();
            let mut files = Vec::new();
            let filter_lower = self.local_filter.to_lowercase();

            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() { dirs.push(LocalItem::Dir(path)); }
                else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if ["mp3", "webm", "m4a", "flac", "wav", "ogg", "opus", "aac", "wma", "alac", "aiff", "m4b"].contains(&ext) {
                        let title = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
                        if filter_lower.is_empty() || title.to_lowercase().contains(&filter_lower) {
                            files.push(LocalItem::File(crate::services::ytdlp::Track {
                                id: title.clone(), title, duration: Some(0.0),
                                local_path: Some(path.to_string_lossy().to_string()), artist: None,source:None,
                                thumbnail_url: None,
                            }));
                        }
                    }
                }
            }
            dirs.sort_by(|a, b| {
                let a = match a { LocalItem::Dir(p) => p.file_name().unwrap_or_default(), _ => std::ffi::OsStr::new("") };
                let b = match b { LocalItem::Dir(p) => p.file_name().unwrap_or_default(), _ => std::ffi::OsStr::new("") };
                a.cmp(b)
            });
            files.sort_by(|a, b| {
                let a = match a { LocalItem::File(t) => &t.title, _ => "" };
                let b = match b { LocalItem::File(t) => &t.title, _ => "" };
                a.cmp(b)
            });

            self.local_items.extend(dirs);
            self.local_items.extend(files);
        }
        if self.local_selected >= self.local_items.len() {
            self.local_selected = self.local_items.len().saturating_sub(1);
        }
    }

    pub fn get_current_folder(&self) -> &BookmarkFolder {
        let mut cur = &self.saved_tree;
        for &i in &self.saved_path { cur = &cur.folders[i]; }
        cur
    }

    pub fn get_current_folder_mut(&mut self) -> &mut BookmarkFolder {
        let mut cur = &mut self.saved_tree;
        for &i in &self.saved_path { cur = &mut cur.folders[i]; }
        cur
    }

    pub fn get_saved_items(&self) -> Vec<SavedItem> {
        let cur = self.get_current_folder();
        let mut v = Vec::new();
        for (i, f) in cur.folders.iter().enumerate() { v.push(SavedItem::Folder { index: i, name: f.name.clone() }); }
        for (i, t) in cur.tracks.iter().enumerate() { v.push(SavedItem::Track { index: i, track: t.clone() }); }
        v
    }

    pub fn save_bookmarks(&self) {
        if let Some(p) = self.saved_file_path.parent() { let _ = fs::create_dir_all(p); }
        let _ = fs::write(&self.saved_file_path, serde_json::to_string_pretty(&self.saved_tree).unwrap_or_default());
    }

    pub fn collect_bookmark_seeds(folder: &BookmarkFolder, out: &mut Vec<crate::services::ytdlp::Track>) {
        out.extend(folder.tracks.iter().cloned());
        for f in &folder.folders { Self::collect_bookmark_seeds(f, out); }
    }

    pub fn collect_bookmark_ids(folder: &BookmarkFolder, out: &mut std::collections::HashSet<String>) {
        for t in &folder.tracks { out.insert(t.id.clone()); }
        for f in &folder.folders { Self::collect_bookmark_ids(f, out); }
    }

    pub fn start_recommendation_fetch(&mut self) {
        if self.recommendations.loading { return; }

        use rand::seq::SliceRandom;

        // Собираем пул seed'ов в зависимости от режима
        let mut seeds: Vec<crate::services::ytdlp::Track> = match self.recommendations.mode {
            RecommendationMode::Bookmarks => {
                let mut s = Vec::new();
                Self::collect_bookmark_seeds(&self.saved_tree, &mut s);
                s
            }
            RecommendationMode::History => {
                // history хранится newest-first — берём последние 50
                self.history.iter().take(50).cloned().collect()
            }
            RecommendationMode::CurrentTrack => {
                self.current.iter().cloned().collect()
            }
            RecommendationMode::Mixed => {
                let mut s = Vec::new();
                Self::collect_bookmark_seeds(&self.saved_tree, &mut s);
                s.extend(self.history.iter().take(50).cloned());
                s
            }
        };

        if seeds.is_empty() {
            let msg = match self.recommendations.mode {
                RecommendationMode::Bookmarks => "Нет закладок для рекомендаций",
                RecommendationMode::History => "История пуста",
                RecommendationMode::CurrentTrack => "Ничего не играет",
                RecommendationMode::Mixed => "Нет ни закладок, ни истории",
            };
            self.set_temp_status(msg, 4);
            return;
        }

        let seed_count = match self.recommendations.mode {
            RecommendationMode::Bookmarks => 4,
            RecommendationMode::History => 6,
            RecommendationMode::CurrentTrack => 1,
            RecommendationMode::Mixed => 6,
        };

        seeds.shuffle(&mut rand::thread_rng());
        seeds.truncate(seed_count);

        let mut existing = std::collections::HashSet::new();
        Self::collect_bookmark_ids(&self.saved_tree, &mut existing);
        for rec in &self.recommendations.items { existing.insert(rec.track.id.clone()); }
        for id in &self.blacklist { existing.insert(id.clone()); }

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let items = recommend::generate(seeds, existing);
            if items.is_empty() {
                let _ = tx.send(Err("Не удалось найти похожие треки".to_string()));
            } else {
                let _ = tx.send(Ok(items));
            }
        });
        self.recommendations.rx = Some(rx);
        self.recommendations.loading = true;
        self.set_temp_status(
            &format!("Генерация рекомендаций ({})...", self.recommendations.mode.label()),
            5,
        );
    }

    pub fn collect_folders_for_picker(
        folder: &super::state::BookmarkFolder,
        items: &mut Vec<super::state::PickerItem>,
        mut path: Vec<usize>,
        prefix: &str,
    ) {
        let current_name = if folder.name == "Root" { "".to_string() } else { folder.name.clone() };
        
        let full_path = if prefix.is_empty() { 
            current_name.clone() 
        } else if current_name.is_empty() { 
            prefix.to_string() 
        } else { 
            format!("{} / {}", prefix, current_name) 
        };

        let display_name = if full_path.is_empty() { "Корень".to_string() } else { full_path.clone() };

        items.push(super::state::PickerItem {
            display_name: format!("📁 {}", display_name), // Добавил иконку папки для красоты
            bookmark_path: Some(path.clone()),
            local_path: None,
        });
        
        for (i, subfolder) in folder.folders.iter().enumerate() {
            path.push(i);
            Self::collect_folders_for_picker(subfolder, items, path.clone(), &full_path);
            path.pop();
        }
    }

    pub fn collect_local_folders_for_picker(current_dir: &std::path::Path, items: &mut Vec<super::state::PickerItem>) {
        if let Ok(entries) = std::fs::read_dir(current_dir) {
            let mut dirs = Vec::new();
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                }
            }
            dirs.sort();
            for dir in dirs {
                items.push(super::state::PickerItem {
                    display_name: format!("{}", dir.file_name().unwrap_or_default().to_string_lossy()),
                    bookmark_path: None,
                    local_path: Some(dir),
                });
            }
        }
    }
}