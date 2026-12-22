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
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.inactive.bg_fill = CARD2;
    style.visuals.widgets.inactive.weak_bg_fill = CARD2;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER2);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.hovered.bg_fill = SURFACE;
    style.visuals.widgets.hovered.weak_bg_fill = SURFACE;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, TEXT2);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.active.bg_fill = SURFACE;
    style.visuals.widgets.active.weak_bg_fill = SURFACE;
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(10);
    style.visuals.selection.bg_fill = Color32::from_rgb(72, 72, 72);
    style.visuals.selection.stroke = Stroke::new(1.0, TEXT);
    style.visuals.text_cursor.stroke = Stroke::new(2.0, TEXT);
    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(10.0, 7.0);
    style.spacing.scroll.bar_width = 4.0;
    ctx.set_style(style);
}

pub(crate) fn sora(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("sora".into()))
}

pub(crate) fn centered<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let w = ui.available_width();
    let cw = w.min(480.0);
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

pub(crate) fn icon_btn(ui: &mut egui::Ui, label: &str, size: f32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(14.0).color(TEXT))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(10)
            .min_size(Vec2::new(size, 36.0)),
    )
}

pub(crate) fn drawer_item(ui: &mut egui::Ui, label: &str, desc: &str, width: f32) -> egui::Response {
    let resp = Frame::new()
        .fill(Color32::TRANSPARENT)
        .corner_radius(10)
        .inner_margin(Margin::symmetric(6, 7))
        .show(ui, |ui| {
            ui.set_width((width - 12.0).max(100.0));
            ui.vertical(|ui| {
                ui.label(RichText::new(label).size(13.0).color(TEXT));
                ui.label(RichText::new(desc).size(10.5).color(TEXT3));
            });
        })
        .response;
    resp.interact(egui::Sense::click())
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
            .font(FontId::new(13.0, FontFamily::Proportional))
            .text_color(TEXT)
            .margin(Margin::symmetric(10, 9)),
    )
}

pub(crate) fn pill_btn(ui: &mut egui::Ui, label: &str, primary: bool) -> egui::Response {
    let (fill, color, stroke) = if primary {
        (TEXT, INK, Stroke::NONE)
    } else {
        (CARD2, TEXT, Stroke::new(1.0, BORDER2))
    };
    ui.add(
        egui::Button::new(RichText::new(label).size(12.5).color(color).strong())
            .fill(fill)
            .stroke(stroke)
            .corner_radius(12)
            .min_size(Vec2::new(ui.available_width(), 42.0)),
    )
}

pub(crate) fn back_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT2))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    )
}

pub(crate) fn empty_box(ui: &mut egui::Ui, icon: &str, title: &str) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(16)
        .inner_margin(Margin::same(24))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(icon).size(30.0).color(TEXT3));
                ui.label(RichText::new(title).font(sora(13.0)).color(TEXT2));
            });
        });
}

pub(crate) fn row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(TEXT3));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(
                egui::Label::new(RichText::new(value).size(12.5).color(TEXT))
                    .wrap_mode(egui::TextWrapMode::Truncate),
            );
        });
    });
}

pub(crate) fn order_card(ui: &mut egui::Ui, o: &OrderRow) {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(14)
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(&o.order_number).font(sora(14.0)).color(TEXT));
            ui.label(RichText::new(format!("Status: {}", status_label(&o.status))).size(12.0).color(TEXT2));
            ui.label(RichText::new(format!("Nama: {}", o.buyer_name)).size(12.0).color(TEXT2));
            ui.label(RichText::new(format!("Total: Rp {}", format_rp(o.total))).size(12.0).color(TEXT2));
            if !o.admin_note.is_empty() {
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
pub(crate) fn link_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(INK).strong())
            .fill(TEXT)
            .corner_radius(10)
            .min_size(Vec2::new(ui.available_width().min(220.0), 36.0)),
    )
}

pub(crate) fn preview_image(ui: &mut egui::Ui, tex: &egui::TextureHandle, max_w: f32, max_h: f32) {
    let size = tex.size_vec2();
    let scale = (max_w / size.x).min(max_h / size.y).min(1.0);
    ui.add(
        egui::Image::new((tex.id(), size * scale))
            .corner_radius(10),
    );
}
