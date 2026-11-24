use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;

use serde::{Serialize};

#[derive(Debug)]
pub enum DownloadEvent {
    Progress(f64),
    Finished(String),
    Error(String),
}
#[derive(Serialize, Debug, Clone)]
pub struct Track {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(default)]
    pub local_path: Option<String>,
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>, // <-- новое
}

impl<'de> serde::Deserialize<'de> for Track {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where D: serde::Deserializer<'de>
    {
        #[derive(serde::Deserialize)]
        struct Raw {
            id: Option<String>,
            title: Option<String>,
            artist: Option<String>,
            uploader: Option<String>,
            channel: Option<String>,
            duration: Option<f64>,
            local_path: Option<String>,
            source: Option<String>,
            webpage_url: Option<String>,
            thumbnail: Option<String>,      // <-- yt-dlp
            thumbnail_url: Option<String>,
        }

        let raw = Raw::deserialize(deserializer)?;
        let mut id = raw.id.unwrap_or_default();
        let mut source = raw.source;

        if let Some(url) = raw.webpage_url {
            if url.contains("soundcloud.com") {
                source = Some("soundcloud".into());
                id = url;
            }
        }

        Ok(Track {
            id,
            title: raw.title.unwrap_or_else(|| "Unknown".into()),
            artist: raw.artist.or(raw.uploader).or(raw.channel),
            duration: raw.duration,
            local_path: raw.local_path,
            source,
            thumbnail_url: raw.thumbnail_url.or(raw.thumbnail),
        })
    }
}

impl Track {
    pub fn url(&self) -> String {
        match self.source.as_deref() {
            Some("soundcloud") => {
                if self.id.starts_with("http") { self.id.clone() }
                else { format!("https://soundcloud.com/{}", self.id) }
            }
            _ => format!("https://www.youtube.com/watch?v={}", self.id),
        }
    }

    pub fn play_target(&self) -> String {
        if let Some(path) = &self.local_path {
            if Path::new(path).exists() {
                return path.clone();
            }
        }
        self.url()
    }
}

pub fn search_youtube(query: &str, n: usize) -> Result<Vec<Track>, String> {
    let output = Command::new("yt-dlp")
        .args([
            &format!("ytsearch{n}:{query}"),
            "--dump-json",
            "--flat-playlist",
            "--no-warnings",
            "--extractor-args", "youtube:player_client=android",
        ])
        .output()
        .map_err(|e| e.to_string())?;

    let mut tracks = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Ok(mut t) = serde_json::from_str::<Track>(line) {
            t.source = Some("youtube".into());
            tracks.push(t);
        }
    }
    Ok(tracks)
}

pub fn search_soundcloud(query: &str, n: usize) -> Result<Vec<Track>, String> {
    let output = Command::new("yt-dlp")
        .args([
            &format!("scsearch{n}:{query}"),
            "--dump-json",
            "--flat-playlist",
            "--no-warnings",
        ])
        .output()
        .map_err(|e| e.to_string())?;

    let mut tracks = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Ok(mut t) = serde_json::from_str::<Track>(line) {
            t.source = Some("soundcloud".into());
            tracks.push(t);
        }
    }
    Ok(tracks)
}

fn parse_progress(line: &str, tx: &mpsc::Sender<DownloadEvent>) -> bool {
    for part in line.split_whitespace() {
        if part.ends_with('%') {
            let clean = part
                .trim_end_matches('%')
                .trim_start_matches(|c: char| !c.is_ascii_digit() && c != '.');
            if let Ok(pct) = clean.parse::<f64>() {
                let _ = tx.send(DownloadEvent::Progress(pct));
                return true;
            }
        }
    }
    false
}

fn run_ytdlp(args: &[&str], tx: &mpsc::Sender<DownloadEvent>) -> Result<String, String> {
    let mut child = Command::new("yt-dlp")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;

    let stderr = child.stderr.take().ok_or("Нет stderr")?;
    let stdout = child.stdout.take().ok_or("Нет stdout")?;

    // Читаем stderr (там прогресс и ошибки) в отдельном потоке.
    let tx_stderr = tx.clone();
    let stderr_thread = std::thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines().flatten() {
            parse_progress(&line, &tx_stderr);
        }
    });

    // Читаем stdout (там финальный путь к файлу) в отдельном потоке.
    let tx_stdout = tx.clone();
    let stdout_thread = std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        let mut last_path = String::new();
        for line in reader.lines().flatten() {
            if parse_progress(&line, &tx_stdout) {
                continue;
            }
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('[') {
                last_path = trimmed.to_string();
            }
        }
        last_path
    });

    let status = child.wait().map_err(|e| e.to_string())?;
    let _ = stderr_thread.join();
    let final_path = stdout_thread.join().unwrap_or_default();

    if status.success() {
        Ok(final_path)
    } else {
        Err("yt-dlp завершился с ошибкой".into())
    }
}

pub fn download(track: &Track, dir: &Path, tx: mpsc::Sender<DownloadEvent>) {
    if let Err(e) = std::fs::create_dir_all(dir) {
        let _ = tx.send(DownloadEvent::Error(format!(
            "Не удалось создать папку: {e}"
        )));
        return;
    }
    let template = format!("{}/%(title)s.%(ext)s", dir.display());

    let args = [
        "--newline",
        "-f",
        "ba/b",
        "-x",
        "--audio-format",
        "mp3",
        "--audio-quality",
        "0",
        "-o",
        &template,
        "--print",
        "after_move:filepath",
        &track.url(),
    ];

    match run_ytdlp(&args, &tx) {
        Ok(path) => {
            let _ = tx.send(DownloadEvent::Finished(path));
        }
        Err(e) => {
            let _ = tx.send(DownloadEvent::Error(e));
        }
    }
}

pub fn download_playlist(url: &str, dir: &Path, tx: mpsc::Sender<DownloadEvent>) {
    if let Err(e) = std::fs::create_dir_all(dir) {
        let _ = tx.send(DownloadEvent::Error(format!(
            "Не удалось создать папку: {e}"
        )));
        return;
    }
    let template = format!(
        "{}/%(playlist_title)s/%(playlist_index)02d - %(title)s.%(ext)s",
        dir.display()
    );

    let args = [
        "--newline",
        "-f",
        "ba/b",
        "-x",
        "--audio-format",
        "mp3",
        "--audio-quality",
        "0",
        "-o",
        &template,
        "--yes-playlist",
        url,
    ];

    match run_ytdlp(&args, &tx) {
        Ok(_) => {
            let _ = tx.send(DownloadEvent::Finished("Плейлист успешно скачан".into()));
        }
        Err(e) => {
            let _ = tx.send(DownloadEvent::Error(e));
        }
    }
}

// =====================================================================
// YouTube Mix для seed-видео (list=RD<id>)
// Возвращает "похожие" треки (без самого seed'а)
// =====================================================================
pub fn fetch_mix(seed_id: &str, n: usize) -> Result<Vec<Track>, String> {
    let url = format!(
        "https://www.youtube.com/watch?v={}&list=RD{}",
        seed_id, seed_id
    );
    let out = Command::new("yt-dlp")
        .args([
            &url,
            "--flat-playlist",
            "--dump-json",
            "--no-warnings",
            "--extractor-args", "youtube:player_client=android",
            "--playlist-end",
            // +1 т.к. seed тоже в списке
            &(n + 1).to_string(),
        ])
        .output()
        .map_err(|e| e.to_string())?;

    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }

    let tracks: Vec<Track> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Track>(l).ok())
        .filter(|t| t.id != seed_id)
        .collect();

    if tracks.is_empty() {
        return Err("Микс пуст".into());
    }
    Ok(tracks)
}

// =====================================================================
// поиск "похожее" по названию
// =====================================================================
pub fn fetch_similar(title: &str,artist: Option<&str>, n: usize) -> Result<Vec<Track>, String> {
    let query = if let Some(a) = artist {
        format!("ytsearch{}: {} - {}", n, a, title)
    } else {
        format!("ytsearch{}: {}", n, title)
    };
    let out = Command::new("yt-dlp")
        .args([
            &query,
            "--dump-json",
            "--flat-playlist",
            "--no-warnings",
            "--extractor-args", "youtube:player_client=android",
        ])
        .output()
        .map_err(|e| e.to_string())?;

    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }

    let tracks: Vec<Track> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Track>(l).ok())
        .collect();

    if tracks.is_empty() {
        return Err("Поиск пуст".into());
    }
    Ok(tracks)
}