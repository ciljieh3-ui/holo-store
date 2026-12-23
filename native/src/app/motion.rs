use super::*;

// ───────────── motion helpers ─────────────

pub(crate) fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub(crate) fn ease_out_quint(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(5)
}

pub(crate) fn back_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Slow aurora glows and drifting dust behind the content. Keeps the dark
/// background alive without pulling attention from the cards.
pub(crate) fn paint_ambient(ui: &egui::Ui, time: f32) {
    let rect = ui.max_rect();
    let p = ui.painter();
    let c1 = egui::pos2(
        rect.right() - rect.width() * 0.10 + (time * 0.13).sin() * 34.0,
        rect.top() + 80.0 + (time * 0.10).cos() * 28.0,
    );
    for i in (1..=7).rev() {
        p.circle_filled(
            c1,
            i as f32 * 46.0,
            Color32::from_rgba_unmultiplied(176, 198, 190, 3),
        );
    }
    let c2 = egui::pos2(
        rect.left() + rect.width() * 0.08 + (time * 0.09 + 1.7).sin() * 30.0,
        rect.bottom() - 120.0 + (time * 0.12 + 0.6).cos() * 36.0,
    );
    for i in (1..=6).rev() {
        p.circle_filled(
            c2,
            i as f32 * 44.0,
            Color32::from_rgba_unmultiplied(168, 168, 190, 3),
        );
    }
    // Faint dust motes drifting up through the page.
    let w = rect.width() + 40.0;
    let h = rect.height() + 40.0;
    for i in 0..12 {
        let s = i as f32;
        let x = rect.left() + (s * 137.5 + time * (5.0 + s * 0.35)).rem_euclid(w) - 20.0;
        let y = rect.top() + (s * 89.3 - time * (7.0 + s * 0.6)).rem_euclid(h) - 20.0;
        let tw = ((time * 0.9 + s * 1.3).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        let r = 0.8 + (s % 3.0) * 0.35;
        p.circle_filled(
            egui::pos2(x, y),
            r,
            Color32::from_rgba_unmultiplied(230, 238, 234, (7.0 + tw * 15.0) as u8),
        );
    }
}

/// Soft animated ring that follows hover on cards.
pub(crate) fn paint_hover_ring(ui: &egui::Ui, rect: egui::Rect, radius: u8, t: f32) {
    if t <= 0.001 {
        return;
    }
    let p = ui.painter();
    let col = lerp_color(BORDER, ACCENT3, t * 0.55);
    p.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, col),
        egui::StrokeKind::Inside,
    );
    let glow = Color32::from_rgba_unmultiplied(208, 208, 208, (t * 24.0) as u8);
    p.rect_stroke(
        rect.expand(1.5),
        CornerRadius::same(radius.saturating_add(2)),
        Stroke::new(4.0, glow),
        egui::StrokeKind::Outside,
    );
}

fn shimmer_block(p: &egui::Painter, rect: egui::Rect, radius: u8, time: f32, phase: f32) {
    p.rect_filled(rect, CornerRadius::same(radius), CARD2);
    let x = rect.left() + ((time * 0.55 + phase).fract()) * (rect.width() + 120.0) - 120.0;
    let clip = p.with_clip_rect(rect.intersect(p.clip_rect()));
    for (k, a) in [(0.0, 8u8), (30.0, 18u8), (60.0, 8u8)] {
        let strip = egui::Rect::from_min_size(
            egui::pos2(x + k, rect.top() + 1.0),
            Vec2::new(30.0, (rect.height() - 2.0).max(1.0)),
        );
        clip.rect_filled(strip, CornerRadius::same(radius.min(8)), Color32::from_rgba_unmultiplied(255, 255, 255, a));
    }
}

/// Shimmering placeholder card shown while the product list loads.
pub(crate) fn skeleton_card(ui: &mut egui::Ui, card_w: f32, time: f32) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(20)
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(card_w - 16.0);
            let img = card_w - 16.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(img, img), egui::Sense::hover());
            shimmer_block(ui.painter(), rect, 14, time, 0.0);
            ui.add_space(10.0);
            let (a, _) = ui.allocate_exact_size(Vec2::new((img * 0.72).max(40.0), 11.0), egui::Sense::hover());
            shimmer_block(ui.painter(), a, 5, time, 0.12);
            ui.add_space(6.0);
            let (b, _) = ui.allocate_exact_size(Vec2::new((img * 0.52).max(30.0), 9.0), egui::Sense::hover());
            shimmer_block(ui.painter(), b, 5, time, 0.2);
            ui.add_space(12.0);
            let bw = (img - 6.0) / 2.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (l, _) = ui.allocate_exact_size(Vec2::new(bw, 28.0), egui::Sense::hover());
                shimmer_block(ui.painter(), l, 14, time, 0.28);
                let (r, _) = ui.allocate_exact_size(Vec2::new(bw, 28.0), egui::Sense::hover());
                shimmer_block(ui.painter(), r, 14, time, 0.34);
            });
        });
}

/// Tiny animated equalizer for the now-playing music card.
pub(crate) fn equalizer(ui: &mut egui::Ui, width: f32, height: f32, time: f32, playing: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let p = ui.painter();
    let n = 5;
    let step = width / n as f32;
    for i in 0..n {
        let k = i as f32;
        let amp = if playing {
            let a = (time * 5.2 + k * 1.7).sin().abs();
            let b = (time * 2.6 + k * 0.9).cos().abs();
            0.22 + 0.78 * a * b
        } else {
            0.18 + 0.08 * k / n as f32
        };
        let h = (height * amp).max(3.0);
        let x = rect.left() + step * (k + 0.5);
        let bar = egui::Rect::from_center_size(egui::pos2(x, rect.center().y), Vec2::new(2.6, h));
        p.rect_filled(
            bar,
            CornerRadius::same(2),
            if playing { ACCENT3 } else { TEXT3 },
        );
    }
}
