use mpris_server::{Player, Metadata, PlaybackStatus};
use std::sync::{mpsc, Arc};

pub enum MprisControl {
    PlayPause,
    Next,
    Prev,
}

pub enum MprisUpdate {
    Status(bool),
    Metadata(String, String),
}

pub fn spawn_mpris() -> (mpsc::Receiver<MprisControl>, mpsc::Sender<MprisUpdate>) {
    let (control_tx, control_rx) = mpsc::channel();
    let (update_tx, update_rx) = mpsc::channel();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let local = tokio::task::LocalSet::new();
        local.block_on(&rt, async move {
        let player = match Player::builder("fishpot")
            .identity("Fishpot")
            .can_play(true)
            .can_pause(true)
            .can_go_next(true)
            .can_go_previous(true)
            .build()
            .await
            {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("[MPRIS] Не удалось создать плеер: {}. Интеграция отключена.", e);
                    return;
                }
            };

            // Оборачиваем в Arc для совместного использования в LocalSet
            let player = Arc::new(player);

            // Обработка команд из интерфейса плеера
            let tx_pb = control_tx.clone();
            player.connect_play_pause(move |_| {
                let _ = tx_pb.send(MprisControl::PlayPause);
            });

            let tx_next = control_tx.clone();
            player.connect_next(move |_| {
                let _ = tx_next.send(MprisControl::Next);
            });

            let tx_prev = control_tx.clone();
            player.connect_previous(move |_| {
                let _ = tx_prev.send(MprisControl::Prev);
            });

            // Запускаем сам MPRIS сервер
            let player_run = Arc::clone(&player);
            tokio::task::spawn_local(async move {
                let _ = player_run.run().await;
            });

            // Цикл обновления метаданных и статуса
            let player_meta = Arc::clone(&player);
            let mut interval = tokio::time::interval(std::time::Duration::from_millis(100));

            loop {
                interval.tick().await;

                while let Ok(upd) = update_rx.try_recv() {
                    match upd {
                        MprisUpdate::Status(playing) => {
                            let status = if playing {
                                PlaybackStatus::Playing
                            } else {
                                PlaybackStatus::Paused
                            };
                            let _ = player_meta.set_playback_status(status).await;
                        }
                        MprisUpdate::Metadata(title, artist) => {
                            let mut meta = Metadata::new();
                            meta.set_title(Some(title));
                            meta.set_artist(Some(vec![artist]));
                            let _ = player_meta.set_metadata(meta).await;
                        }
                    }
                }
            }
        });
    });

    (control_rx, update_tx)
}