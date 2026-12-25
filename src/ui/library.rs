use crate::icons::{self, Icon};
use crate::models::{LibraryData, LibraryTab, Page};
use crate::theme::{arrow_button, card_frame, draw_cover_art_img, format_seconds, icon_button, pill_button, palette};
use eframe::egui::{self, RichText, Rounding, Stroke, Vec2};

pub struct LibraryActions {
    pub navigate: Option<Page>,
    pub search_artist: Option<String>,
    pub play_track_id: Option<String>,
    pub play_playlist_id: Option<(String, bool)>, // (playlist_id, shuffle)
    pub toggle_like_id: Option<String>,
    pub queue_track_id: Option<String>,
    pub remove_from_playlist: Option<(String, usize)>,
    pub rename_playlist: Option<(String, String)>,
    pub move_track: Option<(String, usize, isize)>,
    pub delete_playlist_id: Option<String>,
    pub open_new_playlist: bool,
    pub import_spotify: Option<String>,
}

pub fn show_library(
    ui: &mut egui::Ui,
    tab: &mut LibraryTab,
    library: &LibraryData,
    spotify_open: &mut bool,
    spotify_input: &mut String,
    spotify_busy: bool,
    spotify_status: Option<&str>,
) -> LibraryActions {
    let mut actions = LibraryActions {
        navigate: None,
        search_artist: None,
        play_track_id: None,
        play_playlist_id: None,
        toggle_like_id: None,
        queue_track_id: None,
        remove_from_playlist: None,
        rename_playlist: None,
        move_track: None,
        delete_playlist_id: None,
        open_new_playlist: false,
        import_spotify: None,
    };

    ui.label(
        RichText::new("Bibliotek")
            .size(30.0)
            .strong()
            .color(palette().text_primary),
    );
    ui.label(
        RichText::new("Allt du har sparat, samlat på ett ställe.")
            .size(13.5)
            .color(palette().text_secondary),
    );
    ui.add_space(14.0);

    ui.horizontal(|ui| {
        for (t, label) in [
            (LibraryTab::Liked, "Gillade låtar"),
            (LibraryTab::Playlists, "Spellistor"),
            (LibraryTab::Artists, "Artister"),
            (LibraryTab::Downloaded, "Nedladdat"),
        ] {
            if pill_button(ui, label, *tab == t).clicked() {
                *tab = t;
            }
        }
    });

    ui.add_space(16.0);

    match tab {
        LibraryTab::Playlists => {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Dina spellistor")
                        .size(20.0)
                        .strong()
                        .color(palette().text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if pill_button(ui, "+ Ny spellista", true).clicked() {
                        actions.open_new_playlist = true;
                    }
                    if pill_button(ui, "Importera Spotify", *spotify_open).clicked() {
                        *spotify_open = !*spotify_open;
                    }
                });
            });

            if *spotify_open {
                ui.add_space(8.0);
                card_frame().show(ui, |ui| {
                    ui.label(
                        RichText::new("Importera från Spotify")
                            .size(15.0)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new("Klistra in en publik Spotify-spellistelänk (open.spotify.com/playlist/...) eller sökvägen till Playlist1.json / YourLibrary.json.")
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [ui.available_width() - 120.0, 30.0],
                            egui::TextEdit::singleline(spotify_input)
                                .hint_text("https://open.spotify.com/playlist/..."),
                        );
                        let label = if spotify_busy { "Importerar..." } else { "Importera" };
                        if pill_button(ui, label, true).clicked() && !spotify_busy {
                            let val = spotify_input.trim().to_string();
                            if !val.is_empty() {
                                actions.import_spotify = Some(val);
                            }
                        }
                    });
                    if let Some(st) = spotify_status {
                        ui.add_space(4.0);
                        ui.label(RichText::new(st).size(12.0).color(palette().accent_orange));
                    }
                });
            }
            ui.add_space(10.0);

            let gap = ui.spacing().item_spacing.x;
            let card_w = ((ui.available_width() - gap * 2.0) / 3.0).floor().max(160.0);
            let inner_w = (card_w - 22.0).max(120.0);
            for row in library.playlists.chunks(3) {
                ui.horizontal(|ui| {
                    for pl in row {
                        let total_secs: u32 = pl
                            .track_ids
                            .iter()
                            .filter_map(|id| library.tracks.iter().find(|t| &t.id == id))
                            .map(|t| t.duration_secs)
                            .sum();
                        let mins = total_secs / 60;
                        let secs = total_secs % 60;

                        let frame = egui::Frame::none()
                            .fill(palette().bg_card)
                            .stroke(Stroke::new(1.0_f32, palette().border_subtle))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(egui::Margin::same(10.0));
                        let clicked = frame
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(inner_w);
                                    let pl_cover = library.playlist_cover_url(pl);
                                    let c = draw_cover_art_img(
                                        ui,
                                        Vec2::new(inner_w, 145.0),
                                        pl.cover_color,
                                        &pl.name,
                                        8,
                                        pl_cover.as_deref(),
                                    );
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(&pl.name)
                                            .size(15.0)
                                            .strong()
                                            .color(palette().text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} låtar · {} min {} sek",
                                            pl.track_ids.len(),
                                            mins,
                                            secs
                                        ))
                                        .size(12.0)
                                        .color(palette().text_secondary),
                                    );
                                    c.clicked()
                                })
                                .inner
                            })
                            .inner;
                        if clicked {
                            actions.navigate = Some(Page::Playlist(pl.id.clone()));
                        }
                    }
                });
                ui.add_space(8.0);
            }

            ui.add_space(14.0);
            let dl_count = library.tracks.iter().filter(|t| t.downloaded).count();
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (dl_rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::hover());
                    icons::paint(ui.painter(), dl_rect.center(), Icon::Download, 16.0, palette().accent_orange);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Nedladdat på denna dator")
                                .size(14.5)
                                .strong()
                                .color(palette().text_primary),
                        );
                        ui.label(
                            RichText::new(format!("{dl_count} låtar tillgängliga offline"))
                                .size(12.0)
                                .color(palette().text_secondary),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if pill_button(ui, "Visa nedladdat", false).clicked() {
                            *tab = LibraryTab::Downloaded;
                        }
                    });
                });
            });
        }
        LibraryTab::Liked => {
            let liked: Vec<_> = library.tracks.iter().filter(|t| t.liked).collect();
            render_simple_track_list(ui, "Gillade låtar", &liked, &mut actions);
        }
        LibraryTab::Downloaded => {
            let dl: Vec<_> = library.tracks.iter().filter(|t| t.downloaded).collect();
            render_simple_track_list(ui, "Nedladdade låtar", &dl, &mut actions);
        }
        LibraryTab::Artists => {
            struct ArtistSummary {
                name: String,
                color: [u8; 3],
                track_count: usize,
            }
            let mut artists: Vec<ArtistSummary> = Vec::new();
            for t in &library.tracks {
                if let Some(a) = artists.iter_mut().find(|a| a.name == t.artist) {
                    a.track_count += 1;
                } else {
                    artists.push(ArtistSummary {
                        name: t.artist.clone(),
                        color: t.cover_color,
                        track_count: 1,
                    });
                }
            }
            artists.sort_by(|a, b| a.name.cmp(&b.name));

            ui.label(
                RichText::new("Artister")
                    .size(20.0)
                    .strong()
                    .color(palette().text_primary),
            );
            ui.add_space(10.0);

            for row in artists.chunks(4) {
                ui.columns(4, |cols| {
                    for (col_idx, artist) in row.iter().enumerate() {
                        let ui = &mut cols[col_idx];
                        let frame = egui::Frame::none()
                            .fill(palette().bg_card)
                            .stroke(Stroke::new(1.0_f32, palette().border_subtle))
                            .rounding(Rounding::same(12.0))
                            .inner_margin(egui::Margin::same(12.0));
                        let clicked = frame
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.vertical_centered(|ui| {
                                    let (avatar_rect, resp) = ui.allocate_exact_size(
                                        Vec2::splat(96.0),
                                        egui::Sense::click(),
                                    );
                                    if ui.is_rect_visible(avatar_rect) {
                                        let c = artist.color;
                                        let fill = egui::Color32::from_rgb(c[0], c[1], c[2]);
                                        ui.painter().circle_filled(
                                            avatar_rect.center(),
                                            48.0,
                                            fill,
                                        );
                                        let initial = artist
                                            .name
                                            .chars()
                                            .next()
                                            .unwrap_or('A')
                                            .to_string();
                                        ui.painter().text(
                                            avatar_rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            initial,
                                            egui::FontId::proportional(34.0),
                                            egui::Color32::from_white_alpha(230),
                                        );
                                    }
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(&artist.name)
                                            .size(14.5)
                                            .strong()
                                            .color(palette().text_primary),
                                    );
                                    let sub = if artist.track_count == 1 {
                                        "1 låt".to_string()
                                    } else {
                                        format!("{} låtar", artist.track_count)
                                    };
                                    ui.label(
                                        RichText::new(sub)
                                            .size(12.0)
                                            .color(palette().text_secondary),
                                    );
                                    resp.clicked()
                                })
                                .inner
                            })
                            .inner;
                        if clicked {
                            actions.search_artist = Some(artist.name.clone());
                        }
                    }
                });
                ui.add_space(8.0);
            }
        }
    }

    actions
}

fn render_simple_track_list(
    ui: &mut egui::Ui,
    heading: &str,
    tracks: &[&crate::models::Track],
    actions: &mut LibraryActions,
) {
    card_frame().show(ui, |ui| {
        ui.label(
            RichText::new(heading)
                .size(16.0)
                .strong()
                .color(palette().text_primary),
        );
        ui.add_space(8.0);
        if tracks.is_empty() {
            ui.label(
                RichText::new("Inga låtar här ännu.")
                    .size(13.0)
                    .color(palette().text_secondary),
            );
            return;
        }
        for track in tracks {
            ui.separator();
            ui.horizontal(|ui| {
                let cover_url = track.effective_cover_url();
                if draw_cover_art_img(
                    ui,
                    Vec2::splat(34.0),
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
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(&track.title)
                                    .size(13.5)
                                    .strong()
                                    .color(palette().text_primary),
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
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let hc = if track.liked {
                        palette().accent_orange
                    } else {
                        palette().text_secondary
                    };
                    if icon_button(
                        ui,
                        Icon::Heart { filled: track.liked },
                        Vec2::splat(24.0),
                        14.0,
                        hc,
                    )
                    .clicked()
                    {
                        actions.toggle_like_id = Some(track.id.clone());
                    }
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(format_seconds(track.duration_secs))
                            .size(12.5)
                            .color(palette().text_secondary),
                    );
                });
            });
        }
    });
}

pub fn show_playlist(
    ui: &mut egui::Ui,
    playlist_id: &str,
    library: &LibraryData,
    rename_active: &mut bool,
    rename_buf: &mut String,
    reorder_mode: &mut bool,
) -> LibraryActions {
    let mut actions = LibraryActions {
        navigate: None,
        search_artist: None,
        play_track_id: None,
        play_playlist_id: None,
        toggle_like_id: None,
        queue_track_id: None,
        remove_from_playlist: None,
        rename_playlist: None,
        move_track: None,
        delete_playlist_id: None,
        open_new_playlist: false,
        import_spotify: None,
    };

    let Some(pl) = library.playlists.iter().find(|p| p.id == playlist_id) else {
        ui.label("Spellistan hittades inte.");
        return actions;
    };

    // Breadcrumb
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("‹ Bibliotek  /  Spellistor")
                        .size(12.5)
                        .color(palette().text_secondary),
                )
                .frame(false),
            )
            .clicked()
        {
            actions.navigate = Some(Page::Library);
        }
    });
    ui.add_space(8.0);

    // Headerkort
    let total_secs: u32 = pl
        .track_ids
        .iter()
        .filter_map(|id| library.tracks.iter().find(|t| &t.id == id))
        .map(|t| t.duration_secs)
        .sum();
    let mins = total_secs / 60;
    let secs = total_secs % 60;

    egui::Frame::none()
        .fill(palette().bg_pill_active)
        .stroke(Stroke::new(1.0_f32, palette().border_subtle))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(18.0))
        .show(ui, |ui| {
            let card_w = ui.available_width();
            ui.set_width(card_w);
            ui.horizontal(|ui| {
                ui.set_width(card_w);
                let pl_cover = library.playlist_cover_url(&pl);
                draw_cover_art_img(
                    ui,
                    Vec2::splat(112.0),
                    pl.cover_color,
                    &pl.name,
                    10,
                    pl_cover.as_deref(),
                );
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    if *rename_active {
                        ui.horizontal(|ui| {
                            ui.text_edit_singleline(rename_buf);
                            if pill_button(ui, "Spara", true).clicked() {
                                let n = rename_buf.trim().to_string();
                                if !n.is_empty() {
                                    actions.rename_playlist = Some((pl.id.clone(), n));
                                }
                                *rename_active = false;
                            }
                        });
                    } else {
                        ui.label(
                            RichText::new(&pl.name)
                                .size(30.0)
                                .strong()
                                .color(palette().text_primary),
                        );
                    }
                    ui.label(
                        RichText::new(format!(
                            "{} låtar · {} min {} sek",
                            pl.track_ids.len(),
                            mins,
                            secs
                        ))
                        .size(12.5)
                        .color(palette().text_secondary),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if pill_button(ui, "▶  Spela alla", true).clicked() {
                            actions.play_playlist_id = Some((pl.id.clone(), false));
                        }
                        if pill_button(ui, "Blanda", false).clicked() {
                            actions.play_playlist_id = Some((pl.id.clone(), true));
                        }
                    });
                });

                // Enhetlig bredd på åtgärdsknapparna (enligt fixad Figma-design)
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        let btn_w = 132.0;
                        if ui
                            .add_sized([btn_w, 30.0], egui::Button::new("Byt namn"))
                            .clicked()
                        {
                            *rename_buf = pl.name.clone();
                            *rename_active = true;
                        }
                        let ord_label = if *reorder_mode {
                            "Klar med ordning"
                        } else {
                            "Ändra ordning"
                        };
                        if ui
                            .add_sized([btn_w, 30.0], egui::Button::new(ord_label))
                            .clicked()
                        {
                            *reorder_mode = !*reorder_mode;
                        }
                        if ui
                            .add_sized([btn_w, 30.0], egui::Button::new("Ta bort spellista"))
                            .clicked()
                        {
                            actions.delete_playlist_id = Some(pl.id.clone());
                        }
                    });
                });
            });
        });

    ui.add_space(14.0);

    // Låtlista
    card_frame().show(ui, |ui| {
        if pl.track_ids.is_empty() {
            ui.label(
                RichText::new("Den här spellistan är tom. Lägg till låtar från Sök!")
                    .size(13.5)
                    .color(palette().text_secondary),
            );
            return;
        }
        let len = pl.track_ids.len();
        for (idx, tid) in pl.track_ids.iter().enumerate() {
            let Some(track) = library.tracks.iter().find(|t| &t.id == tid) else {
                continue;
            };
            if idx > 0 {
                ui.separator();
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{}", idx + 1))
                        .size(12.5)
                        .color(palette().text_secondary),
                );
                ui.add_space(6.0);
                let cover_url = track.effective_cover_url();
                if draw_cover_art_img(
                    ui,
                    Vec2::splat(34.0),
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
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(&track.title)
                                    .size(13.5)
                                    .strong()
                                    .color(palette().text_primary),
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

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("×").color(palette().text_secondary))
                                .frame(false),
                        )
                        .on_hover_text("Ta bort från spellista")
                        .clicked()
                    {
                        actions.remove_from_playlist = Some((pl.id.clone(), idx));
                    }
                    if *reorder_mode {
                        if idx + 1 < len && arrow_button(ui, false) {
                            actions.move_track = Some((pl.id.clone(), idx, 1));
                        }
                        if idx > 0 && arrow_button(ui, true) {
                            actions.move_track = Some((pl.id.clone(), idx, -1));
                        }
                    }
                    let hc = if track.liked {
                        palette().accent_orange
                    } else {
                        palette().text_secondary
                    };
                    if icon_button(
                        ui,
                        Icon::Heart { filled: track.liked },
                        Vec2::splat(24.0),
                        14.0,
                        hc,
                    )
                    .clicked()
                    {
                        actions.toggle_like_id = Some(track.id.clone());
                    }
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(format_seconds(track.duration_secs))
                            .size(12.5)
                            .color(palette().text_secondary),
                    );
                });
            });
        }
    });

    actions
}
