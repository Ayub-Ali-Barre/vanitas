use crate::icons::{self, Icon};
use crate::models::{LibraryData, SearchFilter, Track};
use crate::theme::{card_frame, draw_cover_art_img, format_seconds, pill_button, palette};
use eframe::egui::{self, RichText, Rounding, Stroke, Vec2};

pub struct SearchActions {
    pub submit_youtube_search: Option<String>,
    pub play_track_id: Option<String>,
    pub queue_track_id: Option<String>,
    pub add_to_playlist: Option<(String, String)>, // (track_id, playlist_id)
    pub toggle_download_id: Option<String>,
    pub remove_history_idx: Option<usize>,
    pub clear_history: bool,
}

pub fn show(
    ui: &mut egui::Ui,
    query: &mut String,
    filter: &mut SearchFilter,
    library: &LibraryData,
    online_results: &[Track],
    is_searching: bool,
    search_error: Option<&str>,
    focus_search: &mut bool,
    active_track_id: Option<&str>,
) -> SearchActions {
    let mut actions = SearchActions {
        submit_youtube_search: None,
        play_track_id: None,
        queue_track_id: None,
        add_to_playlist: None,
        toggle_download_id: None,
        remove_history_idx: None,
        clear_history: false,
    };

    ui.label(
        RichText::new("Sök")
            .size(30.0)
            .strong()
            .color(palette().text_primary),
    );
    ui.label(
        RichText::new("Hitta låtar, album, artister och spellistor.")
            .size(13.5)
            .color(palette().text_secondary),
    );
    ui.add_space(14.0);

    // Sökfält
    egui::Frame::none()
        .fill(palette().bg_input)
        .stroke(Stroke::new(1.0_f32, palette().border_subtle))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                icons::paint(ui.painter(), icon_rect.center(), Icon::Search, 14.0, palette().text_secondary);
                let resp = ui.add_sized(
                    [ui.available_width() - 165.0, 24.0],
                    egui::TextEdit::singleline(query)
                        .hint_text("Sök efter musik (tryck Enter för YouTube)")
                        .frame(false),
                );
                if *focus_search {
                    resp.request_focus();
                    *focus_search = false;
                }
                let enter_pressed =
                    (resp.lost_focus() || resp.has_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if enter_pressed && !query.trim().is_empty() {
                    actions.submit_youtube_search = Some(query.trim().to_string());
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !query.is_empty() {
                        if pill_button(ui, "Sök YT", true).clicked() {
                            actions.submit_youtube_search = Some(query.trim().to_string());
                        }
                        if ui.button("Rensa").clicked() {
                            query.clear();
                        }
                    } else {
                        ui.label(
                            RichText::new("Ctrl + K")
                                .size(11.5)
                                .color(palette().text_secondary),
                        );
                    }
                });
            });
        });

    ui.add_space(10.0);

    // Filterflikar
    ui.horizontal(|ui| {
        for (f, label) in [
            (SearchFilter::All, "Alla"),
            (SearchFilter::Tracks, "Låtar"),
            (SearchFilter::Albums, "Album"),
            (SearchFilter::Artists, "Artister"),
            (SearchFilter::Playlists, "Spellistor"),
        ] {
            if pill_button(ui, label, *filter == f).clicked() {
                *filter = f;
            }
        }
    });

    ui.add_space(14.0);

    if query.trim().is_empty() {
        // Sökhistorik
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Sökhistorik")
                        .size(16.0)
                        .strong()
                        .color(palette().text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Rensa historik").clicked() {
                        actions.clear_history = true;
                    }
                });
            });
            ui.add_space(8.0);
            if library.search_history.is_empty() {
                ui.label(
                    RichText::new("Ingen sökhistorik ännu.")
                        .size(13.0)
                        .color(palette().text_secondary),
                );
            } else {
                for (i, item) in library.search_history.iter().enumerate() {
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("↺  {item}"))
                                        .size(13.5)
                                        .color(palette().text_primary),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            *query = item.clone();
                            actions.submit_youtube_search = Some(item.clone());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("×").color(palette().text_secondary),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                actions.remove_history_idx = Some(i);
                            }
                        });
                    });
                }
            }
        });
    } else {
        // Kombinera lokala biblioteksträffar + YouTube Music-resultat
        let q = query.trim().to_lowercase();
        let mut combined: Vec<&Track> = library
            .tracks
            .iter()
            .filter(|t| match filter {
                SearchFilter::All => {
                    t.title.to_lowercase().contains(&q)
                        || t.artist.to_lowercase().contains(&q)
                        || t.album.to_lowercase().contains(&q)
                }
                SearchFilter::Tracks => t.title.to_lowercase().contains(&q),
                SearchFilter::Albums => t.album.to_lowercase().contains(&q),
                SearchFilter::Artists => t.artist.to_lowercase().contains(&q),
                SearchFilter::Playlists => false,
            })
            .collect();

        for yt in online_results {
            if !combined.iter().any(|t| t.id == yt.id) {
                combined.push(yt);
            }
        }

        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if is_searching {
                        "Söker på YouTube Music..."
                    } else {
                        "Låtar"
                    })
                    .size(16.0)
                    .strong()
                    .color(palette().text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} resultat", combined.len()))
                            .size(12.5)
                            .color(palette().text_secondary),
                    );
                });
            });

            if let Some(err) = search_error {
                ui.add_space(6.0);
                ui.label(RichText::new(err).size(12.5).color(palette().accent_orange));
            }

            ui.add_space(6.0);

            if combined.is_empty() && !is_searching {
                ui.label(
                    RichText::new("Inga träffar ännu – tryck Enter eller klicka på 'Sök YT' för att söka online.")
                        .size(13.5)
                        .color(palette().text_secondary),
                );
            } else {
                for track in combined {
                    let is_current = active_track_id == Some(track.id.as_str());
                    let row_bg = if is_current {
                        palette().bg_card_hover
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    egui::Frame::none()
                        .fill(row_bg)
                        .rounding(Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let cover_url = track.effective_cover_url();
                                if draw_cover_art_img(
                                    ui,
                                    Vec2::splat(36.0),
                                    track.cover_color,
                                    &track.title,
                                    6,
                                    cover_url.as_deref(),
                                )
                                .clicked()
                                {
                                    actions.play_track_id = Some(track.id.clone());
                                }
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    let title_col = if is_current {
                                        palette().accent_orange
                                    } else {
                                        palette().text_primary
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(&track.title)
                                                    .size(13.5)
                                                    .strong()
                                                    .color(title_col),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        actions.play_track_id = Some(track.id.clone());
                                    }
                                    ui.label(
                                        RichText::new(&track.artist)
                                            .size(12.0)
                                            .color(palette().text_secondary),
                                    );
                                });

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.menu_button(
                                            RichText::new("•••")
                                                .size(13.0)
                                                .color(palette().text_secondary),
                                            |ui| {
                                                if ui.button("▶  Spela nu").clicked() {
                                                    actions.play_track_id = Some(track.id.clone());
                                                    ui.close_menu();
                                                }
                                                if ui.button("☰  Lägg sist i kö").clicked() {
                                                    actions.queue_track_id =
                                                        Some(track.id.clone());
                                                    ui.close_menu();
                                                }
                                                ui.menu_button("+  Lägg till i spellista", |ui| {
                                                    for pl in &library.playlists {
                                                        if ui.button(&pl.name).clicked() {
                                                            actions.add_to_playlist = Some((
                                                                track.id.clone(),
                                                                pl.id.clone(),
                                                            ));
                                                            ui.close_menu();
                                                        }
                                                    }
                                                });
                                                let dl_txt = if track.downloaded {
                                                    "✓  Nedladdad"
                                                } else {
                                                    "⬇  Ladda ner"
                                                };
                                                if ui.button(dl_txt).clicked() {
                                                    actions.toggle_download_id =
                                                        Some(track.id.clone());
                                                    ui.close_menu();
                                                }
                                            },
                                        );
                                        ui.add_space(12.0);
                                        ui.label(
                                            RichText::new(format_seconds(track.duration_secs))
                                                .size(12.5)
                                                .color(palette().text_secondary),
                                        );
                                        ui.add_space(24.0);
                                        ui.label(
                                            RichText::new(&track.album)
                                                .size(12.5)
                                                .color(palette().text_secondary),
                                        );
                                    },
                                );
                            });
                        });
                }
            }
        });
    }

    actions
}
