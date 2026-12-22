use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy)]
pub enum Icon {
    Home,
    Search,
    Library,
    Disc,
    Plus,
    Settings,
    Heart { filled: bool },
    Shuffle,
    Prev,
    Next,
    Play,
    Pause,
    Repeat,
    Lyrics,
    Queue,
    Volume,
    Download,
    ArrowUpRight,
    ChevronUp,
    ChevronDown,
    Close,
    More,
}

/// Ritar en konsekvent vektorikon med 1.6px linjetjocklek (inga system-emojis eller saknade tecken).
pub fn paint(painter: &egui::Painter, center: Pos2, icon: Icon, size: f32, color: Color32) {
    let r = size * 0.5;
    let st = Stroke::new(1.6_f32, color);

    match icon {
        Icon::Home => {
            let roof = [
                Pos2::new(center.x - r * 0.85, center.y - r * 0.05),
                Pos2::new(center.x, center.y - r * 0.85),
                Pos2::new(center.x + r * 0.85, center.y - r * 0.05),
            ];
            painter.line_segment([roof[0], roof[1]], st);
            painter.line_segment([roof[1], roof[2]], st);
            let body = Rect::from_min_max(
                Pos2::new(center.x - r * 0.62, center.y - r * 0.15),
                Pos2::new(center.x + r * 0.62, center.y + r * 0.8),
            );
            painter.line_segment([body.left_top(), body.left_bottom()], st);
            painter.line_segment([body.right_top(), body.right_bottom()], st);
            painter.line_segment([body.left_bottom(), body.right_bottom()], st);
        }
        Icon::Search => {
            let c = Pos2::new(center.x - r * 0.18, center.y - r * 0.18);
            painter.circle_stroke(c, r * 0.55, st);
            painter.line_segment(
                [
                    Pos2::new(center.x + r * 0.22, center.y + r * 0.22),
                    Pos2::new(center.x + r * 0.78, center.y + r * 0.78),
                ],
                st,
            );
        }
        Icon::Library => {
            for dx in [-0.55, -0.05] {
                let x = center.x + r * dx;
                painter.line_segment(
                    [Pos2::new(x, center.y - r * 0.7), Pos2::new(x, center.y + r * 0.75)],
                    st,
                );
            }
            painter.line_segment(
                [
                    Pos2::new(center.x + r * 0.35, center.y - r * 0.68),
                    Pos2::new(center.x + r * 0.75, center.y + r * 0.75),
                ],
                st,
            );
        }
        Icon::Disc => {
            painter.circle_stroke(center, r * 0.75, st);
            painter.circle_filled(center, r * 0.22, color);
        }
        Icon::Plus => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.65, center.y), Pos2::new(center.x + r * 0.65, center.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x, center.y - r * 0.65), Pos2::new(center.x, center.y + r * 0.65)],
                st,
            );
        }
        Icon::Settings => {
            painter.circle_stroke(center, r * 0.42, st);
            for i in 0..6 {
                let a = (i as f32) * std::f32::consts::TAU / 6.0;
                let p1 = Pos2::new(center.x + a.cos() * r * 0.56, center.y + a.sin() * r * 0.56);
                let p2 = Pos2::new(center.x + a.cos() * r * 0.86, center.y + a.sin() * r * 0.86);
                painter.line_segment([p1, p2], st);
            }
        }
        Icon::Heart { filled } => {
            let l = Pos2::new(center.x - r * 0.38, center.y - r * 0.2);
            let r_pt = Pos2::new(center.x + r * 0.38, center.y - r * 0.2);
            let b = Pos2::new(center.x, center.y + r * 0.72);
            let left_edge = Pos2::new(center.x - r * 0.78, center.y - r * 0.05);
            let right_edge = Pos2::new(center.x + r * 0.78, center.y - r * 0.05);
            if filled {
                painter.circle_filled(l, r * 0.4, color);
                painter.circle_filled(r_pt, r * 0.4, color);
                painter.add(egui::Shape::convex_polygon(
                    vec![left_edge, Pos2::new(center.x, center.y - r * 0.25), right_edge, b],
                    color,
                    Stroke::NONE,
                ));
            } else {
                painter.line_segment([b, left_edge], st);
                painter.line_segment([left_edge, Pos2::new(center.x - r * 0.42, center.y - r * 0.55)], st);
                painter.line_segment([Pos2::new(center.x - r * 0.42, center.y - r * 0.55), Pos2::new(center.x, center.y - r * 0.2)], st);
                painter.line_segment([Pos2::new(center.x, center.y - r * 0.2), Pos2::new(center.x + r * 0.42, center.y - r * 0.55)], st);
                painter.line_segment([Pos2::new(center.x + r * 0.42, center.y - r * 0.55), right_edge], st);
                painter.line_segment([right_edge, b], st);
            }
        }
        Icon::Shuffle => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.75, center.y - r * 0.45), Pos2::new(center.x + r * 0.75, center.y + r * 0.45)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x - r * 0.75, center.y + r * 0.45), Pos2::new(center.x + r * 0.75, center.y - r * 0.45)],
                st,
            );
        }
        Icon::Prev => {
            let x = center.x - r * 0.55;
            painter.line_segment([Pos2::new(x, center.y - r * 0.55), Pos2::new(x, center.y + r * 0.55)], st);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x - r * 0.35, center.y),
                    Pos2::new(center.x + r * 0.55, center.y - r * 0.55),
                    Pos2::new(center.x + r * 0.55, center.y + r * 0.55),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Next => {
            let x = center.x + r * 0.55;
            painter.line_segment([Pos2::new(x, center.y - r * 0.55), Pos2::new(x, center.y + r * 0.55)], st);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x + r * 0.35, center.y),
                    Pos2::new(center.x - r * 0.55, center.y - r * 0.55),
                    Pos2::new(center.x - r * 0.55, center.y + r * 0.55),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x - r * 0.38, center.y - r * 0.55),
                    Pos2::new(center.x + r * 0.58, center.y),
                    Pos2::new(center.x - r * 0.38, center.y + r * 0.55),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            let w = r * 0.28;
            let h = r * 0.55;
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(center.x - r * 0.32, center.y), Vec2::new(w, h * 2.0)),
                1.5,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(center.x + r * 0.32, center.y), Vec2::new(w, h * 2.0)),
                1.5,
                color,
            );
        }
        Icon::Repeat => {
            let rect = Rect::from_center_size(center, Vec2::new(r * 1.35, r * 0.95));
            painter.rect_stroke(rect, 3.5, st);
        }
        Icon::Lyrics => {
            let rect = Rect::from_center_size(center, Vec2::new(r * 1.35, r * 1.15));
            painter.rect_stroke(rect, 3.0, st);
            painter.line_segment(
                [Pos2::new(center.x - r * 0.35, center.y - r * 0.18), Pos2::new(center.x + r * 0.35, center.y - r * 0.18)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x - r * 0.35, center.y + r * 0.2), Pos2::new(center.x + r * 0.15, center.y + r * 0.2)],
                st,
            );
        }
        Icon::Queue => {
            for dy in [-0.45, 0.0, 0.45] {
                painter.line_segment(
                    [Pos2::new(center.x - r * 0.65, center.y + r * dy), Pos2::new(center.x + r * 0.65, center.y + r * dy)],
                    st,
                );
            }
        }
        Icon::Volume => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x - r * 0.65, center.y - r * 0.25),
                    Pos2::new(center.x - r * 0.25, center.y - r * 0.25),
                    Pos2::new(center.x + r * 0.15, center.y - r * 0.6),
                    Pos2::new(center.x + r * 0.15, center.y + r * 0.6),
                    Pos2::new(center.x - r * 0.25, center.y + r * 0.25),
                    Pos2::new(center.x - r * 0.65, center.y + r * 0.25),
                ],
                color,
                Stroke::NONE,
            ));
            painter.line_segment(
                [Pos2::new(center.x + r * 0.45, center.y - r * 0.32), Pos2::new(center.x + r * 0.55, center.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x + r * 0.55, center.y), Pos2::new(center.x + r * 0.45, center.y + r * 0.32)],
                st,
            );
        }
        Icon::Download => {
            painter.line_segment(
                [Pos2::new(center.x, center.y - r * 0.65), Pos2::new(center.x, center.y + r * 0.35)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x - r * 0.38, center.y), Pos2::new(center.x, center.y + r * 0.4)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x + r * 0.38, center.y), Pos2::new(center.x, center.y + r * 0.4)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x - r * 0.55, center.y + r * 0.72), Pos2::new(center.x + r * 0.55, center.y + r * 0.72)],
                st,
            );
        }
        Icon::ArrowUpRight => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.5, center.y + r * 0.5), Pos2::new(center.x + r * 0.5, center.y - r * 0.5)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x - r * 0.1, center.y - r * 0.5), Pos2::new(center.x + r * 0.5, center.y - r * 0.5)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x + r * 0.5, center.y - r * 0.5), Pos2::new(center.x + r * 0.5, center.y + r * 0.1)],
                st,
            );
        }
        Icon::ChevronUp => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.5, center.y + r * 0.25), Pos2::new(center.x, center.y - r * 0.25)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x, center.y - r * 0.25), Pos2::new(center.x + r * 0.5, center.y + r * 0.25)],
                st,
            );
        }
        Icon::ChevronDown => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.5, center.y - r * 0.25), Pos2::new(center.x, center.y + r * 0.25)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x, center.y + r * 0.25), Pos2::new(center.x + r * 0.5, center.y - r * 0.25)],
                st,
            );
        }
        Icon::Close => {
            painter.line_segment(
                [Pos2::new(center.x - r * 0.45, center.y - r * 0.45), Pos2::new(center.x + r * 0.45, center.y + r * 0.45)],
                st,
            );
            painter.line_segment(
                [Pos2::new(center.x + r * 0.45, center.y - r * 0.45), Pos2::new(center.x - r * 0.45, center.y + r * 0.45)],
                st,
            );
        }
        Icon::More => {
            for dx in [-0.55, 0.0, 0.55] {
                painter.circle_filled(Pos2::new(center.x + r * dx, center.y), 1.4, color);
            }
        }
    }
}
