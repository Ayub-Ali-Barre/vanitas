use crate::icons::{self, Icon};
use crate::models::{NowPlayingTab, Page, RepeatMode, Track};
use crate::theme::{draw_cover_art_img, draw_mini_waveform, format_seconds, icon_button, palette};
use eframe::egui::{self, RichText, Vec2};

pub struct PlayerBarActions {
    pub toggle_play: bool,
    pub prev: bool,
    pub next: bool,
    pub toggle_shuffle: bool,
    pub toggle_repeat: bool,
    pub toggle_like: bool,
    pub seek_secs: Option<f32>,
    pub set_volume: Option<f32>,
    pub open_now_playing: Option<NowPlayingTab>,
}

pub fn show(
    ui: &mut egui::Ui,
    current_track: Option<&Track>,
    is_playing: bool,
    position_secs: f32,
    shuffle: bool,
    repeat: RepeatMode,
    volume: f32,
    current_page: &Page,
    now_playing_tab: NowPlayingTab,
) -> PlayerBarActions {
    let mut actions = PlayerBarActions {
        toggle_play: false,
        prev: false,
        next: false,
        toggle_shuffle: false,
        toggle_repeat: false,
        toggle_like: false,
        seek_secs: None,
        set_volume: None,
        open_now_playing: None,
    };

    let pal = palette();
    ui.columns(3, |cols| {
        // Vänster: Omslag + Låttitel + Artist + Vågform + Hjärta
        cols[0].horizontal_centered(|ui| {
            if let Some(track) = current_track {
                let cover_url = track.effective_cover_url();
                draw_cover_art_img(
                    ui,
                    Vec2::splat(48.0),
                    track.cover_color,
                    &track.title,
                    8,
                    cover_url.as_deref(),
                );
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&track.title)
                            .size(14.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.label(
                        RichText::new(&track.artist)
                            .size(12.0)
                            .color(pal.text_secondary),
                    );
                });
                ui.add_space(8.0);
                draw_mini_waveform(ui, is_playing, position_secs);
                ui.add_space(4.0);
                let h_color = if track.liked {
                    pal.accent_orange
                } else {
                    pal.text_secondary
                };
                if icon_button(
                    ui,
                    Icon::Heart { filled: track.liked },
                    Vec2::splat(28.0),
                    15.0,
                    h_color,
                )
                .clicked()
                {
                    actions.toggle_like = true;
                }
            } else {
                ui.label(RichText::new("Ingen låt vald").color(pal.text_muted));
            }
        });

        // Mitten: Kontroller + Tidslinje (exakt centrerade, vektorikoner)
        cols[1].vertical_centered(|ui| {
            ui.add_space(4.0);
            let avail_w = ui.available_width();

            let row_w = 180.0_f32;
            let (row_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 36.0), egui::Sense::hover());
            let controls_rect = egui::Rect::from_center_size(row_rect.center(), Vec2::new(row_w, 36.0));
            ui.allocate_new_ui(
                egui::UiBuilder::new()
                    .max_rect(controls_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let shuf_col = if shuffle {
                        palette().accent_orange
                    } else {
                        palette().text_secondary
                    };
                    if icon_button(ui, Icon::Shuffle, Vec2::new(28.0, 36.0), 14.0, shuf_col)
                        .on_hover_text("Blanda")
                        .clicked()
                    {
                        actions.toggle_shuffle = true;
                    }
                    if icon_button(ui, Icon::Prev, Vec2::new(28.0, 36.0), 15.0, palette().text_primary)
                        .on_hover_text("Föregående")
                        .clicked()
                    {
                        actions.prev = true;
                    }

                    // Orange rund play/pause-knapp med instant press-scale
                    let (play_rect, play_resp) =
                        ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::click());
                    if ui.is_rect_visible(play_rect) {
                        let r = if play_resp.is_pointer_button_down_on() {
                            16.5
                        } else if play_resp.hovered() {
                            18.5
                        } else {
                            18.0
                        };
                        ui.painter().circle_filled(play_rect.center(), r, palette().accent_orange);
                        icons::paint(
                            ui.painter(),
                            play_rect.center(),
                            if is_playing { Icon::Pause } else { Icon::Play },
                            14.0,
                            palette().bg_sidebar,
                        );
                    }
                    if play_resp.clicked() {
                        actions.toggle_play = true;
                    }

                    if icon_button(ui, Icon::Next, Vec2::new(28.0, 36.0), 15.0, palette().text_primary)
                        .on_hover_text("Nästa")
                        .clicked()
                    {
                        actions.next = true;
                    }
                    let rep_col = if repeat != RepeatMode::Off {
                        palette().accent_orange
                    } else {
                        palette().text_secondary
                    };
                    let rep_tip = match repeat {
                        RepeatMode::Off => "Upprepa: Av",
                        RepeatMode::All => "Upprepa: Alla",
                        RepeatMode::One => "Upprepa: En låt",
                    };
                    let rep_resp = icon_button(ui, Icon::Repeat, Vec2::new(28.0, 36.0), 14.0, rep_col)
                        .on_hover_text(rep_tip);
                    if repeat == RepeatMode::One && ui.is_rect_visible(rep_resp.rect) {
                        ui.painter().text(
                            rep_resp.rect.center_top() + Vec2::new(9.0, 9.0),
                            egui::Align2::CENTER_CENTER,
                            "1",
                            egui::FontId::proportional(9.5),
                            palette().accent_orange,
                        );
                    }
                    if rep_resp.clicked() {
                        actions.toggle_repeat = true;
                    }
                },
            );

            ui.add_space(2.0);

            let total = current_track.map(|t| t.duration_secs).unwrap_or(0).max(1);
            let mut pos = position_secs.min(total as f32);
            let bar_w = avail_w.min(360.0);
            let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 20.0), egui::Sense::hover());
            let inner_bar = egui::Rect::from_center_size(bar_rect.center(), Vec2::new(bar_w, 20.0));
            ui.allocate_new_ui(
                egui::UiBuilder::new()
                    .max_rect(inner_bar)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.label(
                        RichText::new(format_seconds(pos as u32))
                            .size(11.0)
                            .color(palette().text_secondary),
                    );
                    let slider_w = (bar_w - 76.0).max(100.0);
                    ui.spacing_mut().slider_width = slider_w;
                    let slider = egui::Slider::new(&mut pos, 0.0..=(total as f32))
                        .show_value(false)
                        .trailing_fill(true);
                    if ui.add(slider).changed() {
                        actions.seek_secs = Some(pos);
                    }
                    ui.label(
                        RichText::new(format_seconds(total))
                            .size(11.0)
                            .color(palette().text_secondary),
                    );
                },
            );
        });

        // Höger: Låttext, Kö, Volym
        cols[2].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(12.0);
            let mut vol = volume;
            ui.spacing_mut().slider_width = 90.0;
            let vol_slider = egui::Slider::new(&mut vol, 0.0..=1.0)
                .show_value(false)
                .trailing_fill(true);
            if ui.add(vol_slider).changed() {
                actions.set_volume = Some(vol);
            }
            if icon_button(
                ui,
                Icon::Volume,
                Vec2::splat(26.0),
                14.0,
                palette().text_secondary,
            )
            .on_hover_text("Ljudvolym")
            .clicked()
            {
                actions.set_volume = Some(if volume > 0.01 { 0.0 } else { 0.75 });
            }
            ui.add_space(4.0);

            let queue_active =
                *current_page == Page::NowPlaying && now_playing_tab == NowPlayingTab::Queue;
            let q_col = if queue_active {
                palette().accent_orange
            } else {
                palette().text_secondary
            };
            if icon_button(ui, Icon::Queue, Vec2::splat(28.0), 14.0, q_col)
                .on_hover_text("Uppspelningskö")
                .clicked()
            {
                actions.open_now_playing = Some(NowPlayingTab::Queue);
            }

            let lyrics_active =
                *current_page == Page::NowPlaying && now_playing_tab == NowPlayingTab::Lyrics;
            let l_col = if lyrics_active {
                palette().accent_orange
            } else {
                palette().text_secondary
            };
            if icon_button(ui, Icon::Lyrics, Vec2::splat(28.0), 14.0, l_col)
                .on_hover_text("Låttext")
                .clicked()
            {
                actions.open_now_playing = Some(NowPlayingTab::Lyrics);
            }
        });
    });

    actions
}
