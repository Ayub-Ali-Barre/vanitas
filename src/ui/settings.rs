use crate::models::{AudioQuality, Settings, ThemeMode};
use crate::theme::{card_frame, pill_button, toggle_switch, palette};
use eframe::egui::{self, RichText};

pub struct SettingsActions {
    pub changed: bool,
    pub clear_cache: bool,
}

pub fn show(ui: &mut egui::Ui, settings: &mut Settings) -> SettingsActions {
    let mut actions = SettingsActions {
        changed: false,
        clear_cache: false,
    };

    ui.label(
        RichText::new("Inställningar")
            .size(30.0)
            .strong()
            .color(palette().text_primary),
    );
    ui.label(
        RichText::new("Anpassa ljud, utseende och lagring på den här datorn.")
            .size(13.5)
            .color(palette().text_secondary),
    );
    ui.add_space(16.0);

    ui.columns(2, |cols| {
        // Vänster kolumn: Ljud & uppspelning + Utseende
        card_frame().show(&mut cols[0], |ui| {
            ui.label(
                RichText::new("Ljud & uppspelning")
                    .size(16.0)
                    .strong()
                    .color(palette().text_primary),
            );
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Ljudenhet")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new("Välj högtalare eller hörlurar.")
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("audio_dev")
                        .selected_text(&settings.audio_device)
                        .show_ui(ui, |ui| {
                            for opt in ["Systemstandard", "Hörlurar", "Högtalare"] {
                                if ui
                                    .selectable_value(
                                        &mut settings.audio_device,
                                        opt.to_string(),
                                        opt,
                                    )
                                    .changed()
                                {
                                    actions.changed = true;
                                }
                            }
                        });
                });
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Ljudkvalitet")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new("Kvalitet för strömmad musik.")
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("audio_qual")
                        .selected_text(settings.quality.label())
                        .show_ui(ui, |ui| {
                            for q in [AudioQuality::High, AudioQuality::Medium, AudioQuality::Low] {
                                if ui
                                    .selectable_value(&mut settings.quality, q, q.label())
                                    .changed()
                                {
                                    actions.changed = true;
                                }
                            }
                        });
                });
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Normalisera volym")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new("Jämnar ut volymen mellan låtar.")
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if toggle_switch(ui, &mut settings.normalize_volume).changed() {
                        actions.changed = true;
                    }
                });
            });
        });

        cols[0].add_space(12.0);

        card_frame().show(&mut cols[0], |ui| {
            ui.label(
                RichText::new("Utseende")
                    .size(16.0)
                    .strong()
                    .color(palette().text_primary),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new("Tema")
                    .size(13.5)
                    .strong()
                    .color(palette().text_primary),
            );
            ui.label(
                RichText::new("Välj hur appen ska se ut.")
                    .size(12.0)
                    .color(palette().text_secondary),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (t, label) in [
                    (ThemeMode::Dark, "Mörkt"),
                    (ThemeMode::Light, "Ljust"),
                    (ThemeMode::System, "System"),
                ] {
                    if pill_button(ui, label, settings.theme == t).clicked() {
                        settings.theme = t;
                        actions.changed = true;
                    }
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Genomskinlig glaseffekt")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new("Låt skrivbordet och fönster skymta genom appen.")
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if toggle_switch(ui, &mut settings.glass_effect).changed() {
                        actions.changed = true;
                    }
                });
            });
        });

        // Höger kolumn: Integrationer, Lagring & offline, Om appen
        card_frame().show(&mut cols[1], |ui| {
            ui.label(
                RichText::new("Integrationer")
                    .size(16.0)
                    .strong()
                    .color(palette().text_primary),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Discord Rich Presence")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new("Visa vad du lyssnar på i Discord.")
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if toggle_switch(ui, &mut settings.discord_rpc).changed() {
                        actions.changed = true;
                    }
                });
            });
        });

        cols[1].add_space(12.0);

        card_frame().show(&mut cols[1], |ui| {
            ui.label(
                RichText::new("Lagring & offline")
                    .size(16.0)
                    .strong()
                    .color(palette().text_primary),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Mapp för nedladdade låtar")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new(&settings.downloads_dir)
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Använt cacheutrymme")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new(format!("{} MB lagrat på den här datorn.", settings.cache_mb))
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Rensa cache").clicked() {
                        actions.clear_cache = true;
                    }
                });
            });
        });

        cols[1].add_space(12.0);

        card_frame().show(&mut cols[1], |ui| {
            ui.label(
                RichText::new("Om appen")
                    .size(16.0)
                    .strong()
                    .color(palette().text_primary),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Vanitas")
                            .size(13.5)
                            .strong()
                            .color(palette().text_primary),
                    );
                    ui.label(
                        RichText::new("Version 0.1.0")
                            .size(12.0)
                            .color(palette().text_secondary),
                    );
                });
            });
        });
    });

    actions
}
