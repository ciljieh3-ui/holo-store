use super::*;

pub(crate) fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "manrope".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/Manrope.ttf")).into(),
    );
    fonts.font_data.insert(
        "sora".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/Sora.ttf")).into(),
    );
    fonts.font_data.insert(
        "mono".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/JetBrainsMono.ttf")).into(),
    );
    fonts.font_data.insert(
        "serif".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/InstrumentSerif-Regular.ttf"))
            .into(),
    );
    fonts.font_data.insert(
        "serif_italic".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/InstrumentSerif-Italic.ttf"))
            .into(),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "manrope".into());
    let sora_family = FontFamily::Name("sora".into());
    fonts
        .families
        .entry(sora_family)
        .or_default()
        .insert(0, "sora".into());
    fonts
        .families
        .entry(FontFamily::Name("serif".into()))
        .or_default()
        .insert(0, "serif".into());
    fonts
        .families
        .entry(FontFamily::Name("serif_italic".into()))
        .or_default()
        .insert(0, "serif_italic".into());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "mono".into());
    ctx.set_fonts(fonts);
}

pub(crate) fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = CARD;
    style.visuals.extreme_bg_color = CARD2;
    style.visuals.faint_bg_color = CARD2;
    style.visuals.window_stroke = Stroke::new(1.0, BORDER2);
    style.visuals.window_corner_radius = CornerRadius::same(20);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(12);
    style.visuals.widgets.inactive.bg_fill = CARD2;
    style.visuals.widgets.inactive.weak_bg_fill = CARD2;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER2);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(12);
    style.visuals.widgets.hovered.bg_fill = SURFACE;
    style.visuals.widgets.hovered.weak_bg_fill = SURFACE;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER2);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(12);
    style.visuals.widgets.active.bg_fill = SURFACE;
    style.visuals.widgets.active.weak_bg_fill = SURFACE;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(12);
    style.visuals.selection.bg_fill = Color32::from_rgb(58, 58, 58);
    style.visuals.selection.stroke = Stroke::new(1.0, TEXT);
    style.visuals.text_cursor.stroke = Stroke::new(2.0, TEXT);
    style.animation_time = 0.16;
    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(10.0, 7.0);
    style.spacing.scroll.bar_width = 3.0;
    style.spacing.scroll.floating = true;
    ctx.set_style(style);
}

pub(crate) fn sora(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("sora".into()))
}

pub(crate) fn serif(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("serif".into()))
}

pub(crate) fn serif_italic(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("serif_italic".into()))
}

pub(crate) fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Website body background: dark base with a fine dot grid.
pub(crate) fn paint_dot_grid(ui: &egui::Ui) {
    let rect = ui.max_rect();
    let p = ui.painter();
    let color = Color32::from_rgba_unmultiplied(237, 237, 237, 9);
    let step = 18.0;
    let mut yy = rect.top() + 4.0;
    while yy < rect.bottom() {
        let mut xx = rect.left() + 4.0;
        while xx < rect.right() {
            p.circle_filled(egui::pos2(xx, yy), 0.9, color);
            xx += step;
        }
        yy += step;
    }
}

pub(crate) fn centered<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let w = ui.available_width();
    let cw = (w - 32.0).clamp(200.0, 480.0);
    let pad = ((w - cw) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        ui.vertical(|ui| {
            ui.set_width(cw);
            add(ui)
        })
        .inner
    })
    .inner
}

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

/// Round icon button used in the header, music controls and dialogs.
pub(crate) fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    fill: Option<Color32>,
    border: bool,
    badge: Option<String>,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size), egui::Sense::click());
    let p = ui.painter();
    let c = rect.center();
    if let Some(f) = fill {
        p.circle_filled(c, size / 2.0, f);
    }
    if border {
        p.circle_stroke(c, size / 2.0 - 0.5, Stroke::new(1.0, BORDER2));
    }
    if resp.hovered() {
        p.circle_filled(c, size / 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14));
    }
    if resp.is_pointer_button_down_on() {
        p.circle_filled(c, size / 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22));
    }
    paint_icon(p, icon, rect, TEXT);
    if let Some(b) = badge {
        if !b.is_empty() {
            let bw = (b.chars().count() as f32 * 6.0 + 8.0).max(16.0);
            let br = egui::Rect::from_min_size(
                egui::pos2(rect.right() - bw - 1.0, rect.top() - 1.0),
                Vec2::new(bw, 15.0),
            );
            p.rect_filled(br, CornerRadius::same(8), Color32::from_rgb(220, 72, 72));
            p.text(
                br.center(),
                egui::Align2::CENTER_CENTER,
                b,
                egui::FontId::new(9.0, FontFamily::Proportional),
                Color32::WHITE,
            );
        }
    }
    resp
}

/// Square/rounded icon button (hamburger, logo, drawer close).
pub(crate) fn square_icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    radius: u8,
    fill: Color32,
    border: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(size, size), egui::Sense::click());
    let p = ui.painter();
    let cr = CornerRadius::same(radius);
    p.rect_filled(rect, cr, fill);
    if border {
        p.rect_stroke(rect, cr, Stroke::new(1.0, BORDER2), egui::StrokeKind::Inside);
    }
    if resp.hovered() {
        p.rect_filled(rect, cr, Color32::from_rgba_unmultiplied(255, 255, 255, 12));
    }
    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, cr, Color32::from_rgba_unmultiplied(255, 255, 255, 20));
    }
    paint_icon(p, icon, rect.shrink(size * 0.12), ACCENT3);
    resp
}

pub(crate) fn icon_btn(ui: &mut egui::Ui, _label: &str, size: f32) -> egui::Response {
    // Kept for compatibility; label is ignored and a plain menu glyph is painted.
    icon_glyph(ui, Icon::Menu, size * 0.6, TEXT)
}

pub(crate) fn drawer_item(ui: &mut egui::Ui, label: &str, desc: &str, width: f32) -> egui::Response {
    let resp = Frame::new()
        .fill(Color32::TRANSPARENT)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(8, 8))
        .show(ui, |ui| {
            ui.set_width((width - 16.0).max(100.0));
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(label).size(13.5).strong().color(TEXT));
                    ui.label(RichText::new(desc).size(11.0).color(TEXT3));
                });
            });
        })
        .response;
    resp.interact(egui::Sense::click())
}

/// Round primary action button: white circle with a dark icon.
pub(crate) fn primary_icon_button(ui: &mut egui::Ui, icon: Icon, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let p = ui.painter();
    let c = rect.center();
    p.circle_filled(c, size / 2.0, TEXT);
    if resp.hovered() {
        p.circle_filled(c, size / 2.0, Color32::from_rgb(224, 224, 224));
    }
    if resp.is_pointer_button_down_on() {
        p.circle_filled(c, size / 2.0, Color32::from_rgb(200, 200, 200));
    }
    paint_icon(p, icon, rect, INK);
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BtnKind {
    Primary,
    Soft,
    Outline,
}

/// Website-style pill button. Primary = white fill, Soft = translucent fill,
/// Outline = transparent with a thin border.
pub(crate) fn btn_pill(
    ui: &mut egui::Ui,
    label: &str,
    icon: Option<Icon>,
    kind: BtnKind,
    width: f32,
    height: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());
    let p = ui.painter();
    let cr = CornerRadius::same(24);
    let (fill, stroke, color) = match kind {
        BtnKind::Primary => (TEXT, Stroke::NONE, INK),
        BtnKind::Soft => (
            Color32::from_rgba_unmultiplied(165, 165, 165, 33),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(165, 165, 165, 72)),
            ACCENT3,
        ),
        BtnKind::Outline => (
            Color32::TRANSPARENT,
            Stroke::new(1.0, BORDER2),
            TEXT2,
        ),
    };
    p.rect_filled(rect, cr, fill);
    if kind != BtnKind::Primary {
        p.rect_stroke(rect, cr, stroke, egui::StrokeKind::Inside);
    }
    if resp.hovered() {
        match kind {
            BtnKind::Primary => {
                p.rect_filled(rect, cr, Color32::from_rgb(224, 224, 224));
            }
            BtnKind::Soft => {
                p.rect_filled(rect, cr, Color32::from_rgba_unmultiplied(165, 165, 165, 60));
            }
            BtnKind::Outline => {
                p.rect_filled(rect, cr, Color32::from_rgba_unmultiplied(237, 237, 237, 12));
            }
        }
    }
    if resp.is_pointer_button_down_on() {
        p.rect_filled(rect, cr, Color32::from_rgba_unmultiplied(0, 0, 0, 28));
    }
    let fs = (height * 0.30).clamp(9.5, 12.5);
    let font = FontId::new(fs, FontFamily::Proportional);
    let galley = p.layout_no_wrap(label.to_string(), font.clone(), color);
    let isz = if height < 36.0 { 13.0 } else { 16.0 };
    let iw = if icon.is_some() { isz } else { 0.0 };
    let gap = if icon.is_some() { 7.0 } else { 0.0 };
    let total = galley.size().x + iw + gap;
    let sx = rect.center().x - total / 2.0;
    if let Some(ic) = icon {
        let irect = egui::Rect::from_min_size(
            egui::pos2(sx, rect.center().y - isz / 2.0),
            Vec2::splat(isz),
        );
        paint_icon(p, ic, irect, color);
    }
    p.text(
        egui::pos2(sx + iw + gap, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    resp
}

/// Page title in Instrument Serif with an optional line icon, like the website
/// `.testi-header`.
pub(crate) fn page_header(ui: &mut egui::Ui, icon: Option<Icon>, title: &str, subtitle: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        if let Some(ic) = icon {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::hover());
            paint_icon(ui.painter(), ic, rect, ACCENT3);
        }
        ui.label(RichText::new(title).font(serif(28.0)).color(TEXT));
    });
    if !subtitle.is_empty() {
        ui.add_space(2.0);
        ui.label(RichText::new(subtitle).size(12.5).color(TEXT2));
    }
    ui.add_space(16.0);
}

/// Uppercase form label, like the website `.form-label`.
pub(crate) fn form_label(ui: &mut egui::Ui, label: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(label).font(mono(9.5)).color(TEXT3));
    ui.add_space(3.0);
}

pub(crate) fn text_input(ui: &mut egui::Ui, value: &mut String, hint: &str, password: bool) -> egui::Response {
    let te = if password {
        egui::TextEdit::singleline(value)
            .password(true)
            .hint_text(hint)
    } else {
        egui::TextEdit::singleline(value).hint_text(hint)
    };
    ui.add(
        te.desired_width(f32::INFINITY)
            .font(FontId::new(13.5, FontFamily::Proportional))
            .text_color(TEXT)
            .margin(Margin::symmetric(12, 10)),
    )
}

pub(crate) fn pill_btn(ui: &mut egui::Ui, label: &str, primary: bool) -> egui::Response {
    let w = ui.available_width();
    btn_pill(
        ui,
        label,
        None,
        if primary { BtnKind::Primary } else { BtnKind::Outline },
        w,
        46.0,
    )
}

/// Small pill button like the website `.btn-card` (DETAIL / + KERANJANG).
pub(crate) fn card_btn(ui: &mut egui::Ui, label: &str, primary: bool, width: f32, height: f32) -> egui::Response {
    btn_pill(
        ui,
        label,
        None,
        if primary { BtnKind::Soft } else { BtnKind::Outline },
        width,
        height,
    )
}

pub(crate) fn back_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(10.5).strong().color(TEXT2))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, BORDER2))
            .corner_radius(24),
    )
}

/// Page heading like the website `.testi-header h2` (Instrument Serif).
pub(crate) fn page_title(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).font(serif(28.0)).color(TEXT));
    ui.label(RichText::new(subtitle).size(12.5).color(TEXT2));
}

pub(crate) fn section_heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).font(serif(28.0)).color(TEXT));
    ui.label(RichText::new(subtitle).size(12.5).color(TEXT2));
}

pub(crate) fn empty_box(ui: &mut egui::Ui, icon: Icon, title: &str, desc: &str) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(22)
        .inner_margin(Margin::same(28))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                let (irect, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                ui.painter().rect_filled(irect, CornerRadius::same(14), CARD2);
                ui.painter().rect_stroke(
                    irect,
                    CornerRadius::same(14),
                    Stroke::new(1.0, BORDER),
                    egui::StrokeKind::Inside,
                );
                paint_icon(ui.painter(), icon, irect, TEXT3);
                ui.add_space(12.0);
                ui.label(RichText::new(title).font(serif(22.0)).color(TEXT));
                if !desc.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(desc).size(12.5).color(TEXT2));
                }
            });
        });
}

pub(crate) fn row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.5).color(TEXT2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(
                egui::Label::new(RichText::new(value).size(12.5).color(TEXT).strong())
                    .wrap_mode(egui::TextWrapMode::Truncate),
            );
        });
    });
}

pub(crate) fn order_card(ui: &mut egui::Ui, o: &OrderRow) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(18)
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("KODE ORDER").font(mono(8.5)).color(TEXT3));
            ui.label(RichText::new(&o.order_number).font(mono(15.0)).color(TEXT));
            ui.add_space(6.0);
            row(ui, "Status", &status_label(&o.status));
            row(ui, "Nama", &o.buyer_name);
            row(ui, "Total", &format!("Rp {}", format_rp(o.total)));
            if !o.admin_note.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Catatan: {}", o.admin_note)).size(12.0).color(WARNING));
            }
        });
}

pub(crate) fn status_label(s: &str) -> String {
    let l = s.to_lowercase();
    if l.contains("paid") || l.contains("success") || l.contains("approve") || l.contains("confirm") || l.contains("complete") {
        "Lunas / dikonfirmasi".into()
    } else if l.contains("reject") || l.contains("cancel") {
        "Ditolak".into()
    } else {
        "Menunggu konfirmasi".into()
    }
}

pub(crate) fn auth_err_text(msg: &str) -> String {
    let m = msg.to_lowercase();
    if m.contains("invalid login credentials") {
        "Email atau password salah.".into()
    } else if m.contains("email not confirmed") {
        "Email belum dikonfirmasi. Buka link konfirmasi di email kamu dulu.".into()
    } else if m.contains("user already registered") {
        "Email sudah terdaftar. Silakan masuk.".into()
    } else if m.contains("password should be at least") {
        "Password terlalu pendek. Gunakan minimal 8 karakter.".into()
    } else if m.contains("unable to validate email") || m.contains("invalid email") {
        "Format email tidak valid.".into()
    } else if m.contains("rate limit") || m.contains("too many") {
        "Terlalu banyak percobaan. Tunggu sebentar lalu coba lagi.".into()
    } else if m.contains("failed to fetch") || m.contains("network") || m.contains("koneksi") {
        "Koneksi gagal. Periksa internet lalu coba lagi.".into()
    } else if msg.is_empty() {
        "Autentikasi gagal. Coba lagi.".into()
    } else {
        msg.to_string()
    }
}

pub(crate) fn first_word(s: &str) -> String {
    s.split_whitespace().next().unwrap_or("").chars().take(14).collect()
}

pub(crate) fn referral_code(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase()
        .chars()
        .take(12)
        .collect()
}

pub(crate) fn short_date(s: &str) -> String {
    if s.len() >= 16 {
        format!("{} {}", &s[..10], &s[11..16])
    } else {
        s.to_string()
    }
}

pub(crate) fn rand_part() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let mut x = nanos ^ (std::process::id() << 8);
    let chars = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut out = String::new();
    for _ in 0..6 {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        out.push(chars[((x >> 16) as usize) % chars.len()] as char);
    }
    out
}

pub(crate) fn load_json<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

// ───────────── helpers for Warna / Bebas / Music ─────────────

pub(crate) struct WarnaColor {
    pub name: &'static str,
    pub hex: &'static str,
}

pub(crate) const WARNA_COLORS: &[WarnaColor] = &[
    WarnaColor { name: "Putih", hex: "#ffffff" },
    WarnaColor { name: "Hitam", hex: "#000000" },
    WarnaColor { name: "Merah", hex: "#ef4444" },
    WarnaColor { name: "Biru", hex: "#3b82f6" },
    WarnaColor { name: "Hijau", hex: "#22c55e" },
    WarnaColor { name: "Kuning", hex: "#eab308" },
    WarnaColor { name: "Ungu", hex: "#a855f7" },
    WarnaColor { name: "Pink", hex: "#ec4899" },
    WarnaColor { name: "Oranye", hex: "#f97316" },
    WarnaColor { name: "Cyan", hex: "#06b6d4" },
    WarnaColor { name: "Abu", hex: "#6b7280" },
    WarnaColor { name: "Emas", hex: "#f59e0b" },
];

pub(crate) fn warna_color_info(hex: &str) -> &'static WarnaColor {
    let h = hex.to_lowercase();
    WARNA_COLORS
        .iter()
        .find(|c| c.hex.eq_ignore_ascii_case(&h))
        .unwrap_or(&WARNA_COLORS[0])
}

pub(crate) fn warna_best(product_type: &str) -> &'static [(&'static str, &'static str)] {
    if product_type == "fullbody" {
        &[
            ("#ffffff", "Bersih dan paling Netral untuk seluruh siluet karakter."),
            ("#a855f7", "Nuansa ungu terbaca jelas dari jarak jauh."),
            ("#ec4899", "Pink cerah membuat karakter mudah dikenali."),
            ("#000000", "Elegan dan tidak mencolok di semua peta."),
        ]
    } else {
        &[
            ("#06b6d4", "Kontras tinggi di laras, tetap terlihat terang di latar gelap."),
            ("#ef4444", "Tegas dan mudah dikenali saat aiming."),
            ("#f59e0b", "Kesan mewah, menonjol di bagian body senjata."),
            ("#a855f7", "Cocok untuk efek hologram ungu."),
        ]
    }
}

pub(crate) fn hex_color(hex: &str) -> Color32 {
    let h = hex.trim().trim_start_matches('#');
    let parse = |s: &str| u8::from_str_radix(s, 16).unwrap_or(0);
    if h.len() >= 6 {
        Color32::from_rgb(
            parse(&h[0..2]),
            parse(&h[2..4]),
            parse(&h[4..6]),
        )
    } else {
        Color32::from_rgb(6, 182, 212)
    }
}

pub(crate) fn format_file_size(b: u64) -> String {
    if b < 1024 {
        format!("{b} B")
    } else if b < 1024 * 1024 {
        format!("{:.1} KB", b as f64 / 1024.0)
    } else {
        format!("{:.2} MB", b as f64 / (1024.0 * 1024.0))
    }
}

pub(crate) fn fmt_music_time(sec: f64) -> String {
    if !sec.is_finite() || sec < 0.0 {
        return "0:00".into();
    }
    let s = sec.floor() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// External link row/button used on Free Center, Notifs and Pending pages.
pub(crate) fn link_btn(ui: &mut egui::Ui, label: &str, icon: Option<Icon>) -> egui::Response {
    let w = ui.available_width().min(280.0);
    btn_pill(ui, label, icon, BtnKind::Soft, w, 44.0)
}

pub(crate) fn preview_image(ui: &mut egui::Ui, tex: &egui::TextureHandle, max_w: f32, max_h: f32) {
    let size = tex.size_vec2();
    let scale = (max_w / size.x).min(max_h / size.y).min(1.0);
    ui.add(
        egui::Image::new((tex.id(), size * scale))
            .corner_radius(10),
    );
}
