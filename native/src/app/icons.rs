use super::*;

// ───────────── vector icons (match website line icons) ─────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    Menu,
    Gem,
    Bell,
    Cart,
    Home,
    Music,
    Chat,
    Gift,
    Trophy,
    List,
    Heart,
    Sparkle,
    Upload,
    Settings,
    Send,
    Close,
    Back,
    Search,
    User,
    Lock,
    Copy,
    Check,
    Play,
    Pause,
    Prev,
    Next,
    Crown,
    Card,
    Calendar,
    Clock,
    Camera,
    Refresh,
}

pub(crate) fn paint_icon(p: &egui::Painter, icon: Icon, rect: egui::Rect, color: Color32) {
    let r = rect.shrink(rect.width() * 0.24);
    let sw = (rect.width() * 0.075).clamp(1.3, 2.0);
    let s = Stroke::new(sw, color);
    let x = |t: f32| r.left() + r.width() * t;
    let y = |t: f32| r.top() + r.height() * t;
    let pt = |a: f32, b: f32| egui::pos2(x(a), y(b));
    let poly = |pts: Vec<egui::Pos2>, closed: bool| {
        if closed {
            p.add(egui::Shape::closed_line(pts, s));
        } else {
            p.add(egui::Shape::line(pts, s));
        }
    };
    match icon {
        Icon::Menu => {
            for t in [0.18, 0.5, 0.82] {
                p.line_segment([pt(0.02, t), pt(0.98, t)], s);
            }
        }
        Icon::Gem => {
            poly(
                vec![pt(0.10, 0.38), pt(0.32, 0.12), pt(0.68, 0.12), pt(0.90, 0.38), pt(0.5, 0.94)],
                true,
            );
            p.line_segment([pt(0.10, 0.38), pt(0.90, 0.38)], s);
            p.line_segment([pt(0.34, 0.38), pt(0.5, 0.94)], s);
            p.line_segment([pt(0.66, 0.38), pt(0.5, 0.94)], s);
        }
        Icon::Bell => {
            let mut pts = Vec::new();
            for i in 0..=14 {
                let a = std::f32::consts::PI + std::f32::consts::PI * (i as f32 / 14.0);
                pts.push(egui::pos2(
                    x(0.5) + r.width() * 0.32 * a.cos(),
                    y(0.60) + r.height() * 0.50 * a.sin(),
                ));
            }
            pts.push(pt(0.86, 0.80));
            pts.push(pt(0.14, 0.80));
            pts.push(pt(0.18, 0.60));
            poly(pts, false);
            p.line_segment([pt(0.42, 0.90), pt(0.58, 0.90)], s);
        }
        Icon::Cart => {
            poly(
                vec![
                    pt(0.04, 0.10),
                    pt(0.18, 0.10),
                    pt(0.30, 0.66),
                    pt(0.84, 0.66),
                    pt(0.95, 0.26),
                    pt(0.22, 0.26),
                ],
                false,
            );
            p.circle_stroke(pt(0.32, 0.88), r.width() * 0.07, s);
            p.circle_stroke(pt(0.78, 0.88), r.width() * 0.07, s);
        }
        Icon::Home => {
            poly(
                vec![pt(0.06, 0.46), pt(0.5, 0.08), pt(0.94, 0.46), pt(0.94, 0.92), pt(0.06, 0.92)],
                true,
            );
            poly(vec![pt(0.38, 0.92), pt(0.38, 0.58), pt(0.62, 0.58), pt(0.62, 0.92)], false);
        }
        Icon::Music => {
            poly(vec![pt(0.36, 0.76), pt(0.36, 0.14), pt(0.90, 0.04), pt(0.90, 0.64)], false);
            p.circle_stroke(pt(0.22, 0.76), r.width() * 0.14, s);
            p.circle_stroke(pt(0.76, 0.64), r.width() * 0.14, s);
        }
        Icon::Chat => {
            poly(
                vec![
                    pt(0.08, 0.10),
                    pt(0.92, 0.10),
                    pt(0.92, 0.68),
                    pt(0.46, 0.68),
                    pt(0.22, 0.94),
                    pt(0.22, 0.68),
                    pt(0.08, 0.68),
                ],
                true,
            );
        }
        Icon::Gift => {
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.10, 0.42), pt(0.90, 0.94)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.04, 0.22), pt(0.96, 0.44)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Inside,
            );
            p.line_segment([pt(0.5, 0.20), pt(0.5, 0.94)], s);
            p.circle_stroke(pt(0.36, 0.14), r.width() * 0.13, s);
            p.circle_stroke(pt(0.64, 0.14), r.width() * 0.13, s);
        }
        Icon::Trophy => {
            poly(
                vec![pt(0.22, 0.06), pt(0.78, 0.06), pt(0.72, 0.42), pt(0.5, 0.60), pt(0.28, 0.42)],
                true,
            );
            poly(vec![pt(0.22, 0.12), pt(0.04, 0.18), pt(0.08, 0.38), pt(0.26, 0.42)], false);
            poly(vec![pt(0.78, 0.12), pt(0.96, 0.18), pt(0.92, 0.38), pt(0.74, 0.42)], false);
            p.line_segment([pt(0.5, 0.60), pt(0.5, 0.82)], s);
            p.line_segment([pt(0.30, 0.94), pt(0.70, 0.94)], s);
            p.line_segment([pt(0.36, 0.82), pt(0.64, 0.82)], s);
        }
        Icon::List => {
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.14, 0.10), pt(0.86, 0.94)),
                CornerRadius::same(3),
                s,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.34, 0.03), pt(0.66, 0.20)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Inside,
            );
            for t in [0.46, 0.64, 0.80] {
                p.line_segment([pt(0.30, t), pt(0.70, t)], s);
            }
        }
        Icon::Heart => {
            p.circle_stroke(pt(0.31, 0.34), r.width() * 0.23, s);
            p.circle_stroke(pt(0.69, 0.34), r.width() * 0.23, s);
            poly(vec![pt(0.12, 0.46), pt(0.5, 0.94), pt(0.88, 0.46)], false);
        }
        Icon::Sparkle => {
            poly(
                vec![
                    pt(0.5, 0.02),
                    pt(0.60, 0.40),
                    pt(0.98, 0.5),
                    pt(0.60, 0.60),
                    pt(0.5, 0.98),
                    pt(0.40, 0.60),
                    pt(0.02, 0.5),
                    pt(0.40, 0.40),
                ],
                true,
            );
        }
        Icon::Upload => {
            p.line_segment([pt(0.5, 0.74), pt(0.5, 0.08)], s);
            poly(vec![pt(0.28, 0.30), pt(0.5, 0.08), pt(0.72, 0.30)], false);
            poly(vec![pt(0.08, 0.60), pt(0.08, 0.94), pt(0.92, 0.94), pt(0.92, 0.60)], false);
        }
        Icon::Settings => {
            for (t, k) in [(0.22, 0.32), (0.5, 0.68), (0.78, 0.42)] {
                p.line_segment([pt(0.04, t), pt(0.96, t)], s);
                p.circle_filled(pt(k, t), r.width() * 0.10, BG);
                p.circle_stroke(pt(k, t), r.width() * 0.10, s);
            }
        }
        Icon::Send => {
            poly(
                vec![pt(0.94, 0.06), pt(0.40, 0.86), pt(0.34, 0.56), pt(0.06, 0.48)],
                true,
            );
            p.line_segment([pt(0.34, 0.56), pt(0.94, 0.06)], s);
        }
        Icon::Close => {
            p.line_segment([pt(0.14, 0.14), pt(0.86, 0.86)], s);
            p.line_segment([pt(0.86, 0.14), pt(0.14, 0.86)], s);
        }
        Icon::Back => {
            p.line_segment([pt(0.90, 0.5), pt(0.12, 0.5)], s);
            poly(vec![pt(0.42, 0.20), pt(0.12, 0.5), pt(0.42, 0.80)], false);
        }
        Icon::Search => {
            p.circle_stroke(pt(0.42, 0.42), r.width() * 0.30, s);
            p.line_segment([pt(0.66, 0.66), pt(0.94, 0.94)], s);
        }
        Icon::User => {
            p.circle_stroke(pt(0.5, 0.28), r.width() * 0.20, s);
            let mut pts = Vec::new();
            for i in 0..=12 {
                let a = std::f32::consts::PI + std::f32::consts::PI * (i as f32 / 12.0);
                pts.push(egui::pos2(
                    x(0.5) + r.width() * 0.40 * a.cos(),
                    y(0.96) + r.height() * 0.42 * a.sin(),
                ));
            }
            poly(pts, false);
        }
        Icon::Lock => {
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.14, 0.46), pt(0.86, 0.94)),
                CornerRadius::same(3),
                s,
                egui::StrokeKind::Inside,
            );
            let mut pts = Vec::new();
            for i in 0..=12 {
                let a = std::f32::consts::PI + std::f32::consts::PI * (i as f32 / 12.0);
                pts.push(egui::pos2(
                    x(0.5) + r.width() * 0.24 * a.cos(),
                    y(0.48) + r.height() * 0.30 * a.sin(),
                ));
            }
            poly(pts, false);
        }
        Icon::Copy => {
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.34, 0.34), pt(0.92, 0.94)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Inside,
            );
            poly(vec![pt(0.10, 0.68), pt(0.10, 0.06), pt(0.68, 0.06), pt(0.68, 0.32)], false);
        }
        Icon::Check => {
            poly(vec![pt(0.10, 0.56), pt(0.38, 0.84), pt(0.90, 0.20)], false);
        }
        Icon::Play => {
            p.add(egui::Shape::closed_line(
                vec![pt(0.26, 0.08), pt(0.90, 0.5), pt(0.26, 0.92)],
                s,
            ));
        }
        Icon::Pause => {
            p.rect_filled(egui::Rect::from_min_max(pt(0.22, 0.10), pt(0.40, 0.90)), 1, color);
            p.rect_filled(egui::Rect::from_min_max(pt(0.60, 0.10), pt(0.78, 0.90)), 1, color);
        }
        Icon::Prev => {
            p.add(egui::Shape::closed_line(
                vec![pt(0.78, 0.10), pt(0.26, 0.5), pt(0.78, 0.90)],
                s,
            ));
            p.line_segment([pt(0.14, 0.10), pt(0.14, 0.90)], s);
        }
        Icon::Next => {
            p.add(egui::Shape::closed_line(
                vec![pt(0.22, 0.10), pt(0.74, 0.5), pt(0.22, 0.90)],
                s,
            ));
            p.line_segment([pt(0.86, 0.10), pt(0.86, 0.90)], s);
        }
        Icon::Crown => {
            poly(
                vec![
                    pt(0.08, 0.86),
                    pt(0.04, 0.24),
                    pt(0.30, 0.48),
                    pt(0.5, 0.12),
                    pt(0.70, 0.48),
                    pt(0.96, 0.24),
                    pt(0.92, 0.86),
                ],
                true,
            );
        }
        Icon::Card => {
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.06, 0.20), pt(0.94, 0.80)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Inside,
            );
            p.line_segment([pt(0.06, 0.42), pt(0.94, 0.42)], s);
            p.line_segment([pt(0.16, 0.62), pt(0.46, 0.62)], s);
        }
        Icon::Calendar => {
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.08, 0.18), pt(0.92, 0.92)),
                CornerRadius::same(2),
                s,
                egui::StrokeKind::Inside,
            );
            p.line_segment([pt(0.08, 0.40), pt(0.92, 0.40)], s);
            p.line_segment([pt(0.30, 0.06), pt(0.30, 0.24)], s);
            p.line_segment([pt(0.70, 0.06), pt(0.70, 0.24)], s);
        }
        Icon::Clock => {
            p.circle_stroke(pt(0.5, 0.5), r.width() * 0.44, s);
            poly(vec![pt(0.5, 0.24), pt(0.5, 0.5), pt(0.72, 0.62)], false);
        }
        Icon::Camera => {
            p.rect_stroke(
                egui::Rect::from_min_max(pt(0.06, 0.28), pt(0.94, 0.88)),
                CornerRadius::same(3),
                s,
                egui::StrokeKind::Inside,
            );
            poly(vec![pt(0.32, 0.28), pt(0.38, 0.14), pt(0.62, 0.14), pt(0.68, 0.28)], false);
            p.circle_stroke(pt(0.5, 0.58), r.width() * 0.17, s);
        }
        Icon::Refresh => {
            let mut pts = Vec::new();
            for i in 0..=18 {
                let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * (i as f32 / 18.0) * 0.80;
                pts.push(egui::pos2(
                    x(0.5) + r.width() * 0.38 * a.cos(),
                    y(0.5) + r.height() * 0.38 * a.sin(),
                ));
            }
            poly(pts, false);
            poly(vec![pt(0.72, 0.06), pt(0.92, 0.34), pt(0.60, 0.36)], false);
        }
    }
}

pub(crate) fn icon_glyph(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    paint_icon(ui.painter(), icon, rect, color);
    resp
}
