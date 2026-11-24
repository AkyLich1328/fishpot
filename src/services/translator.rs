use translators::{GoogleTranslator, Translator};

pub fn translate_lyrics(
    lyrics: &[(f64, String)],
    target_lang: &str,
) -> Result<Vec<(f64, String)>, String> {
    let translator = GoogleTranslator::default();
    let mut translated = Vec::new();

    for (time, text) in lyrics {
        if text.is_empty() {
            translated.push((*time, text.clone()));
            continue;
        }
        // Переводим каждую строчку отдельно, чтобы сохранить тайминги
        match translator.translate_sync(text, "", target_lang) {
            Ok(t) => translated.push((*time, t)),
            Err(e) => return Err(format!("Ошибка перевода: {}", e)),
        }
        // Небольшая задержка, чтобы не получить блокировку от Google
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(translated)
}