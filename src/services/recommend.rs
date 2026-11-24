// =====================================================================
// Рекомендации на основе закладок.
// Собирает seed'ы из дерева закладок, тянет YouTube Mix (с fallback
// на поиск), фильтрует шлак и дедуплицирует по нормализованному названию.
// =====================================================================

use crate::services::ytdlp::Track;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc;
use crate::app::RecommendationMode;

#[derive(Clone, Debug)]
pub struct Recommendation {
    pub track: Track,
    pub source_title: String, // "похоже на X" (может быть несколько seed'ов через запятую)
    pub hits: usize,          // сколько seed'ов дали этот трек — чем больше, тем релевантнее
    pub genre: Option<String>,
}

pub struct RecommendationsState {
    pub items: Vec<Recommendation>,
    pub selected: usize,
    pub loading: bool,
    pub rx: Option<mpsc::Receiver<Result<Vec<Recommendation>, String>>>,
    pub last_refresh: Option<std::time::Instant>,
    pub genre_counts: Vec<(String, usize)>,
    pub mode: RecommendationMode,
    pub source_picker_open: bool,
    pub source_picker_selected: usize,
}

impl Default for RecommendationsState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
            loading: false,
            rx: None,
            last_refresh: None,
            genre_counts: Vec::new(),
            mode: RecommendationMode::Bookmarks,
            source_picker_open: false,
            source_picker_selected: 0,
        }
    }
}

const MAX_TOTAL: usize = 60;
const PER_SEED: usize = 20;

// -------------------- фильтры --------------------

fn looks_like_music(t: &Track) -> bool {
    let bad = [
        "[deleted",
        "[private",
        "shorts",
        "#shorts",
        "live stream",
        "1 hour",
        "10 hours",
    ];
    let s = t.title.to_lowercase();
    !bad.iter().any(|b| s.contains(b))
}

fn duration_ok(t: &Track) -> bool {
    // --flat-playlist иногда не отдаёт duration — тогда не режем
    match t.duration {
        Some(d) => d >= 60.0 && d <= 900.0,
        None => true,
    }
}

pub fn normalize(title: &str) -> String {
    title
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn artist_key(track: &Track) -> String {
    if let Some(artist) = track.artist.as_deref() {
        let artist = normalize(artist);

        if !artist.is_empty() && artist != "unknown" {
            return artist;
        }
    }

    if let Some((artist, _)) = track.title.split_once(" - ") {
        let artist = normalize(artist);

        if !artist.is_empty() {
            return artist;
        }
    }

    format!("unknown_{}", track.id)
}

fn select_diverse(candidates: &[Recommendation],limit: usize) -> Vec<Recommendation> {
    let mut selected = Vec::with_capacity(limit);

    let mut selected_indices = HashSet::new();
    let mut artist_counts: HashMap<String, usize> = HashMap::new();
    let mut genre_counts: HashMap<String, usize> = HashMap::new();

    let passes = [
        (2usize, 12usize),
        (3, 18),
        (usize::MAX, usize::MAX),
    ];

    for (artist_limit, genre_limit) in passes {
        for (index, rec) in candidates.iter().enumerate() {
            if selected.len() >= limit {
                return selected;
            }

            if selected_indices.contains(&index) {
                continue;
            }

            let artist = artist_key(&rec.track);
            let genre = rec.genre.clone().unwrap_or_default();

            let artist_count = artist_counts.get(&artist).copied().unwrap_or(0);
            let genre_count = genre_counts.get(&genre).copied().unwrap_or(0);

            if artist_count >= artist_limit {
                continue;
            }

            if !genre.is_empty() && genre_count >= genre_limit {
                continue;
            }

            selected_indices.insert(index);

            *artist_counts.entry(artist).or_insert(0) += 1;

            if !genre.is_empty() {
                *genre_counts.entry(genre).or_insert(0) += 1;
            }

            selected.push(rec.clone());
        }
    }

    selected
}

// -------------------- основная логика --------------------

pub fn generate(
    seeds: Vec<Track>,
    existing_ids: HashSet<String>,
) -> Vec<Recommendation> {
    use rand::seq::SliceRandom;

    let mut by_norm: HashMap<String, Recommendation> = HashMap::new();

    // Уже встреченные ID и названия
    let mut seen_ids = existing_ids;

    for seed in &seeds {
        seen_ids.insert(seed.id.clone());
        seen_ids.insert(normalize(&seed.title));
    }

    for seed in &seeds {
        let mut related =
            crate::services::ytdlp::fetch_mix(&seed.id, PER_SEED)
                .or_else(|_| {
                    crate::services::ytdlp::fetch_similar(
                        &seed.title,
                        seed.artist.as_deref(),
                        PER_SEED,
                    )
                })
                .unwrap_or_default();

        // Случайный порядок результатов от каждого seed
        related.shuffle(&mut rand::thread_rng());

        related.truncate(PER_SEED);

        for track in related {
            if track.id.is_empty() || track.id == seed.id {
                continue;
            }

            if !looks_like_music(&track) || !duration_ok(&track) {
                continue;
            }

            let key = normalize(&track.title);

            if key.is_empty() {
                continue;
            }

            // Исключаем уже прослушанные, сохранённые и добавленные треки
            if seen_ids.contains(&track.id) || seen_ids.contains(&key) {
                continue;
            }

            // Если такое название уже встретилось от другого seed,
            // увеличиваем релевантность, а не добавляем дубликат
            if let Some(rec) = by_norm.get_mut(&key) {
                rec.hits += 1;

                if !rec.source_title.contains(&seed.title) {
                    rec.source_title.push_str(", ");
                    rec.source_title.push_str(&seed.title);
                }

                continue;
            }

            let genre = detect_genre(
                &track.title,
                track.artist.as_deref(),
            )
            .or_else(|| detect_genre(&seed.title, None));

            seen_ids.insert(track.id.clone());
            seen_ids.insert(key.clone());

            by_norm.insert(
                key,
                Recommendation {
                    track,
                    source_title: seed.title.clone(),
                    hits: 1,
                    genre,
                },
            );
        }
    }

    let mut candidates: Vec<Recommendation> =
        by_norm.into_values().collect();

    candidates.shuffle(&mut rand::thread_rng());
    candidates.sort_by(|a, b| b.hits.cmp(&a.hits));

    // Распределяем треки по исполнителям и жанрам
    let result = select_diverse(&candidates, MAX_TOTAL);

    result
}

const GENRE_KEYWORDS: &[(&str, &[&str])] = &[
    ("Lo-Fi",     &["lo-fi", "lofi", "lo fi"]),
    ("Chill",     &["chillout", "chill out", "chill mix", "chillhop"]),
    ("Ambient",   &["ambient"]),
    ("DnB",       &["drum and bass", "drum & bass", "dnb", "d&b", "jungle"]),
    ("House",     &["deep house", "tech house", "progressive house"]),
    ("Techno",    &["techno"]),
    ("Trance",    &["trance"]),
    ("Dubstep",   &["dubstep"]),
    ("Breakcore", &["breakcore", "breakbeat", "break beat"]),
    ("Shoegaze",  &["shoegaze", "shoe gaze"]),
    ("Dream Pop", &["dream pop", "dreampop"]),
    ("Synthwave", &["synthwave", "synth wave", "retrowave"]),
    ("Vaporwave", &["vaporwave"]),
    ("Phonk",     &["phonk"]),
    ("Jazz",      &["jazz"]),
];

pub fn detect_genre(title: &str, artist: Option<&str>) -> Option<String> {
    let text = match artist {
        Some(a) if !a.is_empty() && a != "Unknown" => format!("{} {}", a, title).to_lowercase(),
        _ => title.to_lowercase(),
    };
    for (genre, keywords) in GENRE_KEYWORDS {
        if keywords.iter().any(|kw| text.contains(kw)) {
            return Some((*genre).to_string());
        }
    }
    None
}

pub fn compute_genre_counts(items: &[Recommendation]) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut other = 0usize;
    for rec in items {
        match &rec.genre {
            Some(g) => *counts.entry(g.clone()).or_insert(0) += 1,
            None => other += 1,
        }
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    if other > 0 {
        v.push(("Other".to_string(), other));
    }
    v
}