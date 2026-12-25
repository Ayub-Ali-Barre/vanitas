use crate::icons::{self, Icon};
use crate::models::{LibraryData, Page};
use crate::theme::{draw_cover_art_img, paint_top_specular, palette};
use eframe::egui::{self, Margin, RichText, Rounding, Stroke, Vec2};

pub struct HomeActions {
    pub play_track_id: Option<String>,
    pub navigate: Option<Page>,
}

pub fn show(ui: &mut egui::Ui, library: &LibraryData) -> HomeActions {
    let mut actions = HomeActions {
        play_track_id: None,
        navigate: None,
    };

    let gap = ui.spacing().item_spacing.x;
    let total_w = ui.available_width();

    // 1. Senast spelade (3x2 snabbkort)
    ui.label(
        RichText::new("Senast spelade")
            .size(20.0)
            .strong()
            .color(palette().text_primary),
    );
    ui.add_space(8.0);

    let recent_count = library.tracks.len().min(6);
    let col_w = ((total_w - gap * 2.0) / 3.0).floor().max(150.0);

    for row in 0..2 {
        ui.horizontal(|ui| {
            for col in 0..3 {
                let idx = row * 3 + col;
                if idx >= recent_count {
                    break;
                }
                let track = &library.tracks[idx];
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(col_w, 46.0), egui::Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if ui.is_rect_visible(rect) {
                    let hover_t = ui.ctx().animate_bool(resp.id, resp.hovered());
                    let draw_rect = if resp.is_pointer_button_down_on() {
                        rect.shrink(1.0)
                    } else {
                        rect
                    };
                    let bg = palette().bg_card.lerp_to_gamma(palette().bg_card_hover, hover_t);
                    let border = palette().border_subtle.lerp_to_gamma(palette().accent_orange, hover_t * 0.35);
                    ui.painter().rect(
                        draw_rect,
                        Rounding::same(8.0),
                        bg,
                        Stroke::new(1.0_f32, border),
                    );
                    paint_top_specular(ui.painter(), draw_rect, 8.0);
                    let cover_rect = egui::Rect::from_min_size(
                        draw_rect.min + Vec2::new(7.0, 7.0),
                        Vec2::splat(32.0),
                    );
                    let c = track.cover_color;
                    ui.painter().rect_filled(
                        cover_rect,
                        Rounding::same(6.0),
                        egui::Color32::from_rgb(c[0], c[1], c[2]),
                    );
                    ui.painter().text(
                        egui::pos2(cover_rect.max.x + 10.0, draw_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        &track.title,
                        egui::FontId::proportional(13.5),
                        palette().text_primary,
                    );
                }
                if resp.clicked() {
                    actions.play_track_id = Some(track.id.clone());
                }
            }
        });
    }

    ui.add_space(24.0);

    // 2. Dina favoriter (5 kort)
    ui.label(
        RichText::new("Dina favoriter")
            .size(20.0)
            .strong()
            .color(palette().text_primary),
    );
    ui.add_space(8.0);

    let fav_count = library.tracks.len().min(5);
    let card_outer_w = ((total_w - gap * 4.0) / 5.0).floor().max(120.0);
    let card_inner_w = (card_outer_w - 18.0).max(100.0);

    ui.horizontal(|ui| {
        for idx in 0..fav_count {
            let track = &library.tracks[idx];
            let frame = egui::Frame::none()
                .fill(palette().bg_card)
                .stroke(Stroke::new(1.0_f32, palette().border_subtle))
                .rounding(Rounding::same(12.0))
                .inner_margin(Margin::same(8.0));
            let clicked = frame
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(card_inner_w);
                        let cover_url = track.effective_cover_url();
                        let cover_resp = draw_cover_art_img(
                            ui,
                            Vec2::new(card_inner_w, card_inner_w * 0.88),
                            track.cover_color,
                            &track.title,
                            8,
                            cover_url.as_deref(),
                        );
                        ui.add_space(6.0);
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
                        cover_resp.clicked()
                    })
                    .inner
                })
                .inner;
            if clicked {
                actions.play_track_id = Some(track.id.clone());
            }
        }
    });

    ui.add_space(24.0);

    // 3. Upptäck (3 genre-/topplistkort)
    ui.label(
        RichText::new("Upptäck")
            .size(20.0)
            .strong()
            .color(palette().text_primary),
    );
    ui.add_space(8.0);

    let discover = [
        ("Nordiskt elektroniskt", "Genre", [62, 41, 46]),
        ("Drömpop", "Genre", [37, 52, 62]),
        ("Svenska topplåtar", "Topplista", [52, 39, 69]),
    ];
    let disc_w = ((total_w - gap * 2.0) / 3.0).floor().max(150.0);
    ui.horizontal(|ui| {
        for (title, sub, col) in discover {
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(disc_w, 56.0), egui::Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if ui.is_rect_visible(rect) {
                let hover_t = ui.ctx().animate_bool(resp.id, resp.hovered());
                let draw_rect = if resp.is_pointer_button_down_on() {
                    rect.shrink(1.0)
                } else {
                    rect
                };
                let bg = egui::Color32::from_rgb(col[0], col[1], col[2]);
                let border = palette().border_subtle.lerp_to_gamma(palette().accent_orange, hover_t * 0.4);
                ui.painter().rect(
                    draw_rect,
                    Rounding::same(10.0),
                    bg,
                    Stroke::new(1.0_f32, border),
                );
                paint_top_specular(ui.painter(), draw_rect, 10.0);
                ui.painter().text(
                    egui::pos2(draw_rect.min.x + 16.0, draw_rect.center().y - 8.0),
                    egui::Align2::LEFT_CENTER,
                    title,
                    egui::FontId::proportional(13.5),
                    palette().text_primary,
                );
                ui.painter().text(
                    egui::pos2(draw_rect.min.x + 16.0, draw_rect.center().y + 10.0),
                    egui::Align2::LEFT_CENTER,
                    sub,
                    egui::FontId::proportional(11.5),
                    palette().text_secondary,
                );
                icons::paint(
                    ui.painter(),
                    egui::pos2(draw_rect.max.x - 20.0, draw_rect.center().y),
                    Icon::ArrowUpRight,
                    13.0,
                    if resp.hovered() {
                        palette().text_primary
                    } else {
                        palette().text_secondary
                    },
                );
            }
            if resp.clicked() {
                actions.navigate = Some(Page::Search);
            }
        }
    });

    actions
}
