use super::*;

impl App {
    pub(crate) fn splash_ui(&mut self, ctx: &egui::Context, elapsed: Duration) {
        let left = Duration::from_millis(1050).saturating_sub(elapsed);
        let alpha = (left.as_secs_f32() / 0.30).clamp(0.0, 1.0);
        let screen = ctx.screen_rect();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("splash")));
        p.rect_filled(screen, CornerRadius::ZERO, BG);
        let c = screen.center();
        let t = elapsed.as_secs_f32();
        let logo_t = (t / 0.52).clamp(0.0, 1.0);
        let logo_e = back_out(logo_t);
        let logo_cy = c.y - 50.0 + (1.0 - ease_out_quint(logo_t)) * 16.0;
        let logo_c = egui::pos2(c.x, logo_cy);
        // Soft floating bubbles drifting around the logo, like the website splash.
        for (dx, dy, rad, phase) in [
            (-130.0, -220.0, 55.0, 0.0),
            (120.0, -170.0, 38.0, 1.2),
            (-110.0, 190.0, 30.0, 2.4),
            (125.0, 230.0, 46.0, 0.8),
            (5.0, -270.0, 20.0, 1.8),
        ] {
            let off = (t * 2.2 + phase).sin() * 12.0;
            let drift = (t * 1.4 + phase).cos() * 5.0;
            let pos = egui::pos2(c.x + dx + drift, c.y + dy + off);
            let a = |v: u8| ((v as f32) * alpha) as u8;
            p.circle_filled(pos, rad, Color32::from_rgba_unmultiplied(255, 255, 255, a(10)));
            p.circle_stroke(
                pos,
                rad,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, a(16))),
            );
        }
        // Expanding pulse rings behind the mark.
        for k in 0..2 {
            let ph = (t * 0.95 + k as f32 * 0.42).fract();
            let rr = 42.0 + ph * 42.0;
            let ra = (1.0 - ph) * (1.0 - ph) * 34.0 * alpha;
            p.circle_stroke(
                logo_c,
                rr,
                Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, ra as u8)),
            );
        }
        let a = |v: u8| ((v as f32) * alpha) as u8;
        let glow = Color32::from_rgba_unmultiplied(236, 236, 236, a((12.0 + 6.0 * (t * 7.0).sin()) as u8));
        p.circle_filled(logo_c, 52.0 * logo_e.max(0.2), glow);
        let logo = egui::Rect::from_center_size(logo_c, Vec2::splat(72.0 * logo_e));
        p.rect_filled(logo, CornerRadius::same((22.0 * logo_e) as u8), Color32::from_rgba_unmultiplied(236, 236, 236, a(255)));
        paint_icon(
            &p,
            Icon::Gem,
            logo.shrink(20.0 * logo_e),
            Color32::from_rgba_unmultiplied(10, 10, 10, a(255)),
        );
        let text_e = ease_out_quint(((t - 0.16) / 0.36).clamp(0.0, 1.0));
        let ta = alpha * text_e;
        p.text(
            egui::pos2(c.x, c.y + 30.0 + (1.0 - text_e) * 12.0),
            Align2::CENTER_CENTER,
            "HOLOSTORE",
            sora(26.0),
            Color32::from_rgba_unmultiplied(242, 242, 242, (255.0 * ta) as u8),
        );
        p.text(
            egui::pos2(c.x, c.y + 58.0 + (1.0 - text_e) * 9.0),
            Align2::CENTER_CENTER,
            "KATALOG DIGITAL",
            mono(10.0),
            Color32::from_rgba_unmultiplied(173, 173, 173, (255.0 * ta) as u8),
        );
    }
}
