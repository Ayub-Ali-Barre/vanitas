use crate::icons::{self, Icon};
use crate::models::ThemeMode;
use eframe::egui::{self, Color32, Margin, Rounding, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, OnceLock};

/// Färgpalett: Primary Black, Secondary Ultramarine, Tertiary Aqua med genomskinlig glaseffekt.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg_main: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_pill_active: Color32,
    pub bg_input: Color32,
    pub border_subtle: Color32,
    pub specular_edge: Color32,
    pub accent_orange: Color32,
    pub accent_orange_tint: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub is_dark: bool,
}

const fn glass(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(
        ((r as u16 * a as u16) / 255) as u8,
        ((g as u16 * a as u16) / 255) as u8,
        ((b as u16 * a as u16) / 255) as u8,
        a,
    )
}

pub const DARK_PALETTE: Palette = Palette {
    // Primary: Black (genomskinligt svart glas)
    bg_main: glass(6, 8, 14, 192),
    bg_sidebar: glass(4, 5, 10, 212),
    // Secondary: Ultramarine-tonade glaskort & aktiva element
    bg_card: glass(15, 20, 44, 178),
    bg_card_hover: glass(28, 38, 86, 205),
    bg_pill_active: glass(36, 54, 156, 200),
    bg_input: glass(10, 14, 30, 195),
    border_subtle: glass(255, 255, 255, 20),
    specular_edge: Color32::TRANSPARENT,
    // Tertiary: Aqua accent
    accent_orange: Color32::from_rgb(0x22, 0xE6, 0xD8),
    accent_orange_tint: glass(34, 230, 216, 42),
    text_primary: Color32::from_rgb(0xF2, 0xF6, 0xFB),
    text_secondary: Color32::from_rgb(0xA6, 0xB5, 0xD4),
    text_muted: Color32::from_rgb(0x88, 0x98, 0xBA),
    is_dark: true,
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg_main: glass(240, 245, 252, 215),
    bg_sidebar: glass(226, 234, 248, 225),
    bg_card: glass(255, 255, 255, 210),
    bg_card_hover: glass(232, 238, 255, 230),
    bg_pill_active: glass(46, 68, 210, 38),
    bg_input: glass(235, 240, 250, 220),
    border_subtle: glass(46, 68, 210, 65),
    specular_edge: Color32::from_rgba_premultiplied(255, 255, 255, 180),
    accent_orange: Color32::from_rgb(0x00, 0x9E, 0x99),
    accent_orange_tint: glass(0, 158, 153, 35),
    text_primary: Color32::from_rgb(0x0A, 0x0E, 0x1A),
    text_secondary: Color32::from_rgb(0x3B, 0x46, 0x64),
    text_muted: Color32::from_rgb(0x55, 0x62, 0x82),
    is_dark: false,
};

pub static mut ACTIVE_PALETTE: Palette = DARK_PALETTE;

pub fn palette() -> Palette {
    unsafe { ACTIVE_PALETTE }
}

pub const PALETTE: Palette = DARK_PALETTE;

pub const SOLID_DARK_PALETTE: Palette = Palette {
    bg_main: Color32::from_rgb(8, 10, 16),
    bg_sidebar: Color32::from_rgb(5, 7, 12),
    bg_card: Color32::from_rgb(16, 20, 40),
    bg_card_hover: Color32::from_rgb(28, 36, 76),
    bg_pill_active: Color32::from_rgb(36, 54, 148),
    bg_input: Color32::from_rgb(12, 15, 28),
    border_subtle: Color32::from_rgb(34, 42, 74),
    specular_edge: Color32::TRANSPARENT,
    accent_orange: Color32::from_rgb(0x22, 0xE6, 0xD8),
    accent_orange_tint: glass(34, 230, 216, 42),
    text_primary: Color32::from_rgb(0xF2, 0xF6, 0xFB),
    text_secondary: Color32::from_rgb(0xA6, 0xB5, 0xD4),
    text_muted: Color32::from_rgb(0x88, 0x98, 0xBA),
    is_dark: true,
};

pub const SOLID_LIGHT_PALETTE: Palette = Palette {
    bg_main: Color32::from_rgb(240, 245, 252),
    bg_sidebar: Color32::from_rgb(226, 234, 248),
    bg_card: Color32::from_rgb(255, 255, 255),
    bg_card_hover: Color32::from_rgb(232, 238, 255),
    bg_pill_active: Color32::from_rgb(212, 222, 248),
    bg_input: Color32::from_rgb(235, 240, 250),
    border_subtle: Color32::from_rgb(206, 214, 235),
    specular_edge: Color32::TRANSPARENT,
    accent_orange: Color32::from_rgb(0x00, 0x9E, 0x99),
    accent_orange_tint: glass(0, 158, 153, 35),
    text_primary: Color32::from_rgb(0x0A, 0x0E, 0x1A),
    text_secondary: Color32::from_rgb(0x3B, 0x46, 0x64),
    text_muted: Color32::from_rgb(0x55, 0x62, 0x82),
    is_dark: false,
};

pub fn resolve_palette(mode: ThemeMode, glass_enabled: bool) -> Palette {
    match (mode, glass_enabled) {
        (ThemeMode::Dark | ThemeMode::System, true) => DARK_PALETTE,
        (ThemeMode::Dark | ThemeMode::System, false) => SOLID_DARK_PALETTE,
        (ThemeMode::Light, true) => LIGHT_PALETTE,
        (ThemeMode::Light, false) => SOLID_LIGHT_PALETTE,
    }
}

/// Bäddar in Space Grotesk (från UI/UX Pro Max) som primärt typsnitt.
pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "SpaceGrotesk".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/SpaceGrotesk.ttf")).into(),
    );
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "SpaceGrotesk".to_owned());
    }
    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode, glass_enabled: bool) {
    let p = resolve_palette(mode, glass_enabled);
    unsafe {
        ACTIVE_PALETTE = p;
    }

    let mut visuals = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = p.bg_main;
    visuals.window_fill = p.bg_card;
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_card;
    visuals.widgets.noninteractive.bg_fill = p.bg_card;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.inactive.bg_fill = p.bg_card;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.hovered.bg_fill = p.bg_card_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.bg_fill = p.accent_orange;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(4, 6, 12));
    visuals.selection.bg_fill = p.accent_orange_tint;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_orange);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 7.0);
    style.visuals.window_rounding = Rounding::same(12.0);
    style.animation_time = 0.16;
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    let p = palette();
    egui::Frame::none()
        .fill(p.bg_card)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::same(18.0))
}

pub fn paint_top_specular(_painter: &egui::Painter, _rect: egui::Rect, _inset: f32) {}

pub fn pill_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let p = palette();
    let (bg, fg) = if active {
        (p.accent_orange, Color32::from_rgb(4, 6, 12))
    } else {
        (p.bg_card, p.text_primary)
    };
    let btn = egui::Button::new(egui::RichText::new(label).size(13.0).strong().color(fg))
        .fill(bg)
        .stroke(if active {
            Stroke::NONE
        } else {
            Stroke::new(1.0_f32, p.border_subtle)
        })
        .rounding(Rounding::same(8.0))
        .min_size(Vec2::new(0.0, 32.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: Vec2,
    icon_size: f32,
    color: Color32,
) -> egui::Response {
    let p = palette();
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let press_scale = if resp.is_pointer_button_down_on() { 0.88 } else { 1.0 };
        let col = if resp.hovered() && color == p.text_secondary {
            p.text_primary
        } else {
            color
        };
        icons::paint(ui.painter(), rect.center(), icon, icon_size * press_scale, col);
    }
    resp
}

enum CoverEntry {
    Loading,
    Ready(egui::TextureHandle),
    Failed,
}

struct CoverCache {
    entries: HashMap<String, CoverEntry>,
    tx: Sender<(String, Option<egui::ColorImage>)>,
    rx: Receiver<(String, Option<egui::ColorImage>)>,
}

impl CoverCache {
    fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            entries: HashMap::new(),
            tx,
            rx,
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok((url, img_opt)) = self.rx.try_recv() {
            match img_opt {
                Some(img) => {
                    let tex = ctx.load_texture(
                        format!("cover:{url}"),
                        img,
                        egui::TextureOptions::LINEAR,
                    );
                    self.entries.insert(url, CoverEntry::Ready(tex));
                }
                None => {
                    self.entries.insert(url, CoverEntry::Failed);
                }
            }
        }
    }

    fn get_or_fetch(&mut self, ctx: &egui::Context, url: &str) -> Option<egui::TextureHandle> {
        self.poll(ctx);
        match self.entries.get(url) {
            Some(CoverEntry::Ready(tex)) => return Some(tex.clone()),
            Some(CoverEntry::Loading) | Some(CoverEntry::Failed) => return None,
            None => {}
        }
        self.entries.insert(url.to_string(), CoverEntry::Loading);
        let url_s = url.to_string();
        let tx = self.tx.clone();
        let ctx_c = ctx.clone();
        std::thread::spawn(move || {
            let img = fetch_and_decode_cover(&url_s);
            let _ = tx.send((url_s, img));
            ctx_c.request_repaint();
        });
        None
    }
}

fn cover_cache() -> &'static Mutex<CoverCache> {
    static CACHE: OnceLock<Mutex<CoverCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(CoverCache::new()))
}

fn fetch_and_decode_cover(url: &str) -> Option<egui::ColorImage> {
    use std::io::Read;
    let resp = ureq::get(url)
        .set("User-Agent", "Mozilla/5.0")
        .timeout(std::time::Duration::from_secs(6))
        .call()
        .ok()?;
    let mut bytes = Vec::new();
    resp.into_reader().take(4 * 1024 * 1024).read_to_end(&mut bytes).ok()?;
    let dyn_img = image::load_from_memory(&bytes).ok()?;
    let w = dyn_img.width();
    let h = dyn_img.height();
    let side = w.min(h);
    let x = (w - side) / 2;
    let y = (h - side) / 2;
    let mut sq = dyn_img.crop_imm(x, y, side, side);
    if side > 256 {
        sq = sq.resize(256, 256, image::imageops::FilterType::Triangle);
    }
    let rgba = sq.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

pub fn draw_cover_art(
    ui: &mut egui::Ui,
    size: Vec2,
    color: [u8; 3],
    title: &str,
    radius: u8,
) -> egui::Response {
    draw_cover_art_img(ui, size, color, title, radius, None)
}

pub fn draw_cover_art_img(
    ui: &mut egui::Ui,
    size: Vec2,
    color: [u8; 3],
    title: &str,
    radius: u8,
    cover_url: Option<&str>,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let draw_rect = if response.is_pointer_button_down_on() {
            rect.shrink(1.5)
        } else {
            rect
        };
        let tex_opt = cover_url.and_then(|u| {
            cover_cache()
                .lock()
                .ok()
                .and_then(|mut c| c.get_or_fetch(ui.ctx(), u))
        });
        if let Some(tex) = tex_opt {
            egui::Image::new(&tex)
                .rounding(Rounding::same(radius as f32))
                .paint_at(ui, draw_rect);
            paint_top_specular(ui.painter(), draw_rect, radius as f32);
        } else {
            let painter = ui.painter();
            let base = Color32::from_rgb(color[0], color[1], color[2]);
            let darker = Color32::from_rgb(
                color[0].saturating_sub(35),
                color[1].saturating_sub(35),
                color[2].saturating_sub(35),
            );
            painter.rect_filled(draw_rect, Rounding::same(radius as f32), darker);
            let top_rect = egui::Rect::from_min_max(
                draw_rect.min,
                egui::pos2(draw_rect.max.x, draw_rect.min.y + draw_rect.height() * 0.58),
            );
            painter.rect_filled(top_rect, Rounding::same(radius as f32), base);
            paint_top_specular(painter, draw_rect, radius as f32);
            let initial = title.chars().next().unwrap_or('V').to_string();
            painter.text(
                draw_rect.center(),
                egui::Align2::CENTER_CENTER,
                initial,
                egui::FontId::proportional(draw_rect.height() * 0.36),
                Color32::from_white_alpha(225),
            );
        }
    }
    response
}

pub fn draw_mini_waveform(ui: &mut egui::Ui, playing: bool, time_secs: f32) {
    let p = palette();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 16.0), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let phases = [0.0_f32, 1.4, 2.7, 0.8];
        for (i, phase) in phases.iter().enumerate() {
            let h = if playing {
                4.0 + ((time_secs * 5.0 + phase).sin().abs()) * 9.0
            } else {
                3.5 + (i % 2) as f32 * 2.5
            };
            let x = rect.min.x + 2.0 + (i as f32) * 4.2;
            let y_top = rect.center().y - h * 0.5;
            let bar = egui::Rect::from_min_size(egui::pos2(x, y_top), Vec2::new(2.4, h));
            ui.painter().rect_filled(
                bar,
                1.2,
                if playing { p.accent_orange } else { p.text_muted },
            );
        }
    }
}

pub fn draw_logo_badge(ui: &mut egui::Ui) {
    let p = palette();
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(33.0), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(9.0), p.accent_orange);
        let cx = rect.center().x;
        let cy = rect.center().y;
        let bars = [(-6.0, 5.0), (-2.0, 9.0), (2.0, 7.0), (6.0, 4.0)];
        for (dx, half_h) in bars {
            painter.line_segment(
                [egui::pos2(cx + dx, cy - half_h), egui::pos2(cx + dx, cy + half_h)],
                Stroke::new(2.2_f32, Color32::from_rgb(4, 6, 12)),
            );
        }
    }
}

pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let p = palette();
    let desired_size = Vec2::new(40.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool(response.id, *on);
        let bg = p.bg_card_hover.lerp_to_gamma(p.accent_orange, how_on);
        let radius = rect.height() / 2.0;
        ui.painter().rect_filled(rect, radius, bg);
        let circle_x = egui::lerp((rect.min.x + radius)..=(rect.max.x - radius), how_on);
        ui.painter().circle_filled(
            egui::pos2(circle_x, rect.center().y),
            radius - 3.0,
            Color32::WHITE,
        );
    }
    response
}

pub fn arrow_button(ui: &mut egui::Ui, up: bool) -> bool {
    let p = palette();
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let draw_rect = if resp.is_pointer_button_down_on() {
            rect.shrink(1.0)
        } else {
            rect
        };
        let bg = if resp.hovered() { p.bg_card_hover } else { p.bg_input };
        ui.painter().rect_filled(draw_rect, Rounding::same(6.0), bg);
        let col = if resp.hovered() { p.text_primary } else { p.text_secondary };
        icons::paint(
            ui.painter(),
            draw_rect.center(),
            if up { Icon::ChevronUp } else { Icon::ChevronDown },
            11.0,
            col,
        );
    }
    resp.clicked()
}

pub fn format_seconds(secs: u32) -> String {
    let m = secs / 60;
    let s = secs % 60;
    format!("{m}:{s:02}")
}
