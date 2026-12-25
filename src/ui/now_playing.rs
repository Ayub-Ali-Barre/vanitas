use crate::icons::{self, Icon};
use crate::lyrics::LyricsState;
use crate::models::{LibraryData, NowPlayingTab, Track};
use crate::theme::{arrow_button, card_frame, draw_cover_art_img, format_seconds, icon_button, pill_button, palette};
use eframe::egui::{self, RichText, Rounding, Vec2};

pub struct NowPlayingActions {
    pub seek_secs: Option<f32>,
    pub play_track_id: Option<String>,
    pub remove_queue_idx: Option<usize>,
    pub move_queue: Option<(usize, isize)>,
    pub clear_queue: bool,
}

pub fn show(
    ui: &mut egui::Ui,
    tab: &mut NowPlayingTab,
    current_track: Option<&Track>,
    position_secs: f32,
    lyrics_state: &LyricsState,
    queue: &[String],
    library: &LibraryData,
) -> NowPlayingActions {
    let mut actions = NowPlayingActions {
        seek_secs: None,
        play_track_id: None,
        remove_queue_idx: None,
        move_queue: None,
        clear_queue: false,
    };

    let (title, subtitle) = match tab {
        NowPlayingTab::Lyrics => ("Låttext", "Följ låten medan den spelas."),
        NowPlayingTab::Queue => (
            "Uppspelningskö",
            "Se vad som kommer härnäst och ändra uppspelningsordningen.",
        ),
    };

    ui.label(
        RichText::new(title)
            .size(30.0)
            .strong()
            .color(palette().text_primary),
    );
    ui.label(
        RichText::new(subtitle)
            .size(13.5)
            .color(palette().text_secondary),
    );
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        if pill_button(ui, "Låttext", *tab == NowPlayingTab::Lyrics).clicked() {
            *tab = NowPlayingTab::Lyrics;
        }
        if pill_button(ui, "Kö", *tab == NowPlayingTab::Queue).clicked() {
            *tab = NowPlayingTab::Queue;
        }
    });

    ui.add_space(14.0);

    let total_w = ui.available_width();
    let left_outer_w = 246.0_f32;
    let right_outer_w = (total_w - left_outer_w - 14.0).max(320.0);

    ui.horizontal_top(|ui| {
        // Vänster kolumn: "Spelas nu"-kort (explicit vertikal layout)
        ui.allocate_ui(Vec2::new(left_outer_w, 340.0), |ui| {
            card_frame().show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(left_outer_w - 34.0);
                    if let Some(track) = current_track {
                        let art_w = left_outer_w - 34.0;
                        let cover_url = track.effective_cover_url();
                        draw_cover_art_img(
                            ui,
                            Vec2::new(art_w, art_w),
                            track.cover_color,
                            &track.title,
                            10,
                            cover_url.as_deref(),
                        );
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(&track.title)
                                .size(18.0)
                                .strong()
                                .color(palette().text_primary),
                        );
                        ui.label(
                            RichText::new(format!("{} · {}", track.artist, track.album))
                                .size(12.5)
                                .color(palette().text_secondary),
                        );
                    } else {
                        ui.label(
                            RichText::new("Ingen låt spelas")
                                .size(14.0)
                                .color(palette().text_secondary),
                        );
                    }
                });
            });
        });

        ui.add_space(6.0);

        // Höger kolumn: Låttext eller Kö (explicit vertikal layout)
        ui.allocate_ui(Vec2::new(right_outer_w, 340.0), |ui| {
            card_frame().show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(right_outer_w - 34.0);
                    ui.set_min_height(310.0);
                    match tab {
                        NowPlayingTab::Lyrics => match lyrics_state {
                            LyricsState::Idle => {
                                ui.centered_and_justified(|ui| {
                                    ui.label(
                                        RichText::new("Välj en låt för att visa låttext.")
                                            .color(palette().text_secondary),
                                    );
                                });
                            }
                            LyricsState::Loading => {
                                ui.centered_and_justified(|ui| {
                                    ui.label(
                                        RichText::new("Hämtar synkad låttext...")
                                            .color(palette().text_secondary),
                                    );
                                });
                            }
                            LyricsState::NotFound => {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(95.0);
                                    ui.label(RichText::new("♪").size(26.0).color(palette().accent_orange));
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new("Ingen låttext hittades")
                                            .size(18.0)
                                            .strong()
                                            .color(palette().text_primary),
                                    );
                                    ui.label(
                                        RichText::new("Låten kan fortfarande spelas som vanligt.")
                                            .size(12.5)
                                            .color(palette().text_secondary),
                                    );
                                });
                            }
                            LyricsState::Found(lines) => {
                                ui.horizontal(|ui| {
                                    let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                                    ui.painter().circle_filled(dot_r.center(), 3.5, palette().accent_orange);
                                    ui.label(
                                        RichText::new("SYNKAD LÅTTEXT")
                                            .size(10.5)
                                            .strong()
                                            .color(palette().accent_orange),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new("Klicka på en rad för att hoppa dit")
                                                    .size(11.5)
                                                    .color(palette().text_secondary),
                                            );
                                        },
                                    );
                                });
                                ui.add_space(10.0);

                                let active_idx = lines
                                    .iter()
                                    .enumerate()
                                    .rev()
                                    .find(|(_, l)| position_secs >= l.time_secs)
                                    .map(|(i, _)| i);

                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    for (i, line) in lines.iter().enumerate() {
                                        let is_active = active_idx == Some(i);
                                        let bg = if is_active {
                                            palette().accent_orange_tint
                                        } else {
                                            egui::Color32::TRANSPARENT
                                        };
                                        let txt_col = if is_active {
                                            palette().accent_orange
                                        } else {
                                            palette().text_primary
                                        };

                                        let resp = egui::Frame::none()
                                            .fill(bg)
                                            .rounding(Rounding::same(8.0))
                                            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(format_seconds(
                                                            line.time_secs as u32,
                                                        ))
                                                        .size(11.5)
                                                        .color(if is_active {
                                                            palette().accent_orange
                                                        } else {
                                                            palette().text_muted
                                                        }),
                                                    );
                                                    ui.add_space(14.0);
                                                    let r = ui.add(
                                                        egui::Button::new(
                                                            RichText::new(&line.text)
                                                                .size(if is_active { 17.0 } else { 15.0 })
                                                                .strong()
                                                                .color(txt_col),
                                                        )
                                                        .frame(false),
                                                    );
                                                    r.clicked()
                                                })
                                                .inner
                                            })
                                            .inner;
                                        if resp {
                                            actions.seek_secs = Some(line.time_secs);
                                        }
                                    }
                                });
                            }
                        },
                        NowPlayingTab::Queue => {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Spelas nu")
                                        .size(15.5)
                                        .strong()
                                        .color(palette().text_primary),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Rensa kö").clicked() {
                                        actions.clear_queue = true;
                                    }
                                });
                            });
                            if let Some(track) = current_track {
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    let cover_url = track.effective_cover_url();
                                    draw_cover_art_img(
                                        ui,
                                        Vec2::splat(34.0),
                                        track.cover_color,
                                        &track.title,
                                        6,
                                        cover_url.as_deref(),
                                    );
                                    ui.add_space(6.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(&track.title)
                                                .size(13.5)
                                                .strong()
                                                .color(palette().text_primary),
                                        );
                                        ui.label(
                                            RichText::new(&track.artist)
                                                .size(12.0)
                                                .color(palette().text_secondary),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(format_seconds(track.duration_secs))
                                                    .size(12.0)
                                                    .color(palette().text_secondary),
                                            );
                                        },
                                    );
                                });
                            }

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("Nästa i kön")
                                    .size(15.5)
                                    .strong()
                                    .color(palette().text_primary),
                            );
                            ui.add_space(6.0);

                            if queue.is_empty() {
                                ui.label(
                                    RichText::new("Kön är tom.")
                                        .size(13.0)
                                        .color(palette().text_secondary),
                                );
                            } else {
                                let qlen = queue.len();
                                for (idx, tid) in queue.iter().enumerate() {
                                    let Some(track) = library.tracks.iter().find(|t| &t.id == tid) else {
                                        continue;
                                    };
                                    ui.horizontal(|ui| {
                                        let cover_url = track.effective_cover_url();
                                        if draw_cover_art_img(
                                            ui,
                                            Vec2::splat(32.0),
                                            track.cover_color,
                                            &track.title,
                                            6,
                                            cover_url.as_deref(),
                                        )
                                        .clicked()
                                        {
                                            actions.play_track_id = Some(track.id.clone());
                                        }
                                        ui.add_space(6.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(&track.title)
                                                    .size(13.5)
                                                    .strong()
                                                    .color(palette().text_primary),
                                            );
                                            ui.label(
                                                RichText::new(&track.artist)
                                                    .size(12.0)
                                                    .color(palette().text_secondary),
                                            );
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_button(
                                                    ui,
                                                    Icon::Close,
                                                    Vec2::splat(22.0),
                                                    10.0,
                                                    palette().text_secondary,
                                                )
                                                .on_hover_text("Ta bort från kö")
                                                .clicked()
                                                {
                                                    actions.remove_queue_idx = Some(idx);
                                                }
                                                ui.add_space(6.0);
                                                if idx + 1 < qlen && arrow_button(ui, false) {
                                                    actions.move_queue = Some((idx, 1));
                                                }
                                                if idx > 0 && arrow_button(ui, true) {
                                                    actions.move_queue = Some((idx, -1));
                                                }
                                                ui.add_space(10.0);
                                                ui.label(
                                                    RichText::new(format_seconds(track.duration_secs))
                                                        .size(12.0)
                                                        .color(palette().text_secondary),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(4.0);
                                }
                            }
                        }
                    }
                });
            });
        });
    });

    actions
}
