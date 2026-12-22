use crate::icons::{self, Icon};
use crate::models::{LibraryData, Page, Playlist};
use crate::theme::{draw_logo_badge, palette};
use eframe::egui::{self, RichText, Rounding, Vec2};

pub struct SidebarActions {
    pub navigate: Option<Page>,
    pub create_playlist_name: Option<String>,
}

pub fn show(
    ui: &mut egui::Ui,
    current_page: &Page,
    library: &LibraryData,
    new_playlist_open: &mut bool,
    new_playlist_draft: &mut String,
) -> SidebarActions {
    let mut actions = SidebarActions {
        navigate: None,
        create_playlist_name: None,
    };

    ui.set_max_width(188.0);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.set_max_width(188.0);
    ui.add_space(6.0);
        draw_logo_badge(ui);
        ui.add_space(4.0);
        ui.label(
            RichText::new("Vanitas")
                .size(19.0)
                .strong()
                .color(palette().text_primary),
        );
    });

    ui.add_space(22.0);

    if nav_item(ui, Icon::Home, "Hem", *current_page == Page::Home) {
        actions.navigate = Some(Page::Home);
    }
    if nav_item(ui, Icon::Search, "Sök", *current_page == Page::Search) {
        actions.navigate = Some(Page::Search);
    }
    if nav_item(ui, Icon::Library, "Bibliotek", *current_page == Page::Library) {
        actions.navigate = Some(Page::Library);
    }

    ui.add_space(20.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            RichText::new("SPELLISTOR")
                .size(10.5)
                .strong()
                .color(palette().text_muted),
        );
    });
    ui.add_space(4.0);

    let list_max_h = (ui.available_height() - 64.0).max(80.0);
    egui::ScrollArea::vertical()
        .id_salt("sidebar_playlists")
        .max_height(list_max_h)
        .show(ui, |ui| {
            for pl in &library.playlists {
                let is_active = matches!(current_page, Page::Playlist(id) if id == &pl.id);
                if nav_item(ui, Icon::Disc, &pl.name, is_active) {
                    actions.navigate = Some(Page::Playlist(pl.id.clone()));
                }
            }
        });

    if *new_playlist_open {
        ui.add_space(6.0);
        let resp = ui.add_sized(
            [ui.available_width(), 30.0],
            egui::TextEdit::singleline(new_playlist_draft).hint_text("Namn på spellista..."),
        );
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let trimmed = new_playlist_draft.trim().to_string();
            if !trimmed.is_empty() {
                actions.create_playlist_name = Some(trimmed);
            }
            new_playlist_draft.clear();
            *new_playlist_open = false;
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.add_sized([86.0, 28.0], egui::Button::new("Skapa")).clicked() {
                let trimmed = new_playlist_draft.trim().to_string();
                if !trimmed.is_empty() {
                    actions.create_playlist_name = Some(trimmed);
                }
                new_playlist_draft.clear();
                *new_playlist_open = false;
            }
            if ui.add_sized([86.0, 28.0], egui::Button::new("Avbryt")).clicked() {
                new_playlist_draft.clear();
                *new_playlist_open = false;
            }
        });
    } else if nav_item(ui, Icon::Plus, "Ny spellista", false) {
        *new_playlist_open = true;
    }

    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        ui.add_space(8.0);
        if nav_item(ui, Icon::Settings, "Inställningar", *current_page == Page::Settings) {
            actions.navigate = Some(Page::Settings);
        }
    });

    actions
}

fn nav_item(ui: &mut egui::Ui, icon: Icon, label: &str, active: bool) -> bool {
    let desired = Vec2::new(ui.available_width(), 36.0);
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let hover_t = ui.ctx().animate_bool(response.id, response.hovered());
        let draw_rect = if response.is_pointer_button_down_on() {
            rect.shrink(1.0)
        } else {
            rect
        };
        let fill = if active {
            palette().bg_pill_active
        } else {
            egui::Color32::TRANSPARENT.lerp_to_gamma(palette().bg_card, hover_t)
        };
        let icon_color = if active {
            palette().accent_orange
        } else if response.hovered() {
            palette().text_primary
        } else {
            palette().text_secondary
        };
        let text_color = if active || response.hovered() {
            palette().text_primary
        } else {
            palette().text_secondary
        };

        ui.painter().rect_filled(draw_rect, Rounding::same(8.0), fill);
        icons::paint(
            ui.painter(),
            egui::pos2(draw_rect.min.x + 20.0, draw_rect.center().y),
            icon,
            15.0,
            icon_color,
        );
        ui.painter().text(
            egui::pos2(draw_rect.min.x + 38.0, draw_rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(14.0),
            text_color,
        );
    }
    response.clicked()
}

pub fn make_playlist(name: String, idx: usize) -> Playlist {
    Playlist {
        id: format!("p_{}", idx),
        name,
        cover_color: [108, 56, 214],
        track_ids: Vec::new(),
    }
}
