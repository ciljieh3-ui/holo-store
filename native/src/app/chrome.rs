use super::*;

impl App {
    pub(crate) fn header(&mut self, ctx: &egui::Context) {
        let logged_in = self.session.is_some();
        let name = self.display_name();
        let cart_count = self.cart_count();
        let unseen = self
            .broadcasts
            .iter()
            .filter(|b| !self.seen_notifs.contains(&b.id))
            .count();
        egui::TopBottomPanel::top("header")
            .frame(Frame::new().fill(BG2).inner_margin(Margin::symmetric(16, 8)))
            .show(ctx, |ui| {
                if cfg!(target_os = "android") {
                    ui.add_space(26.0);
                }
                let avail = ui.available_width();
                let cw = avail.min(480.0);
                let pad = ((avail - cw) / 2.0).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(pad);
                    ui.allocate_ui_with_layout(
                        Vec2::new(cw, 44.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if square_icon_button(
                                ui,
                                Icon::Menu,
                                42.0,
                                21,
                                Color32::from_rgba_unmultiplied(237, 237, 237, 10),
                                true,
                            )
                            .clicked()
                            {
                                self.drawer = true;
                            }
                            if square_icon_button(ui, Icon::Gem, 34.0, 10, Color32::TRANSPARENT, true)
                                .clicked()
                            {
                                self.go(Page::Home);
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("HOLOSTORE").font(sora(13.0)).color(TEXT),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                self.go(Page::Home);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                // Avatar circle with initial letter.
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::splat(36.0),
                                    egui::Sense::click(),
                                );
                                let p = ui.painter();
                                p.circle_filled(rect.center(), 18.0, ACCENT3);
                                let initial = if logged_in {
                                    name.chars().next().unwrap_or('H').to_uppercase().to_string()
                                } else {
                                    "M".to_string()
                                };
                                p.text(
                                    rect.center(),
                                    Align2::CENTER_CENTER,
                                    initial,
                                    sora(12.5),
                                    INK,
                                );
                                if resp.clicked() {
                                    if logged_in {
                                        if let Some(s) = &self.session {
                                            self.account_name = s.display_name.clone();
                                            self.account_pw.clear();
                                            self.account_msg.clear();
                                        }
                                        self.account_open = true;
                                    } else {
                                        self.open_auth(AuthMode::Login);
                                    }
                                }
                                let cart_badge = if cart_count > 0 {
                                    Some(format!("{cart_count}"))
                                } else {
                                    None
                                };
                                if icon_button(ui, Icon::Cart, 40.0, None, false, cart_badge).clicked() {
                                    self.go(Page::Cart);
                                }
                                let notif_badge = if unseen > 0 {
                                    Some(format!("{unseen}"))
                                } else {
                                    None
                                };
                                if icon_button(ui, Icon::Bell, 40.0, None, false, notif_badge).clicked() {
                                    self.go(Page::Notifs);
                                }
                            });
                        },
                    );
                });
            });
    }

    pub(crate) fn drawer_ui(&mut self, ctx: &egui::Context) {
        let t = ctx.animate_bool_with_time_and_easing(
            egui::Id::new("drawer_anim"),
            self.drawer,
            0.36,
            egui::emath::easing::cubic_out,
        );
        if !self.drawer && t < 0.01 {
            return;
        }
        let closing = !self.drawer;
        let screen = ctx.screen_rect();
        let width = (screen.width() * 0.84).clamp(280.0, 360.0);
        let logged_in = self.session.is_some();
        let name = self.display_name();
        let unseen = self
            .broadcasts
            .iter()
            .filter(|b| !self.seen_notifs.contains(&b.id))
            .count();
        let mut go: Option<Page> = None;
        let mut open_auth = false;
        let mut open_account = false;
        let mut close = false;

        egui::Area::new(egui::Id::new("drawer"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let full = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), screen.size());
                let bg = ui.allocate_rect(full, egui::Sense::click());
                ui.painter().rect_filled(
                    full,
                    CornerRadius::ZERO,
                    Color32::from_black_alpha((190.0 * t) as u8),
                );
                let offset = -(1.0 - t) * (width + 28.0);
                let drawer_rect =
                    egui::Rect::from_min_size(egui::pos2(offset, 0.0), Vec2::new(width, screen.height()));
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(drawer_rect)
                        .layout(Layout::top_down(Align::Min)),
                );
                child.set_opacity(t);
                if closing {
                    child.disable();
                }
                Frame::new()
                    .fill(CARD)
                    .corner_radius(CornerRadius { nw: 0, ne: 22, sw: 0, se: 22 })
                    .inner_margin(Margin::symmetric(16, 14))
                    .show(&mut child, |ui| {
                        ui.set_width(width - 32.0);
                        ui.set_min_height(screen.height() - 28.0);
                        if cfg!(target_os = "android") {
                            ui.add_space(24.0);
                        }
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(46.0), egui::Sense::hover());
                            let p = ui.painter();
                            p.circle_filled(rect.center(), 23.0, ACCENT3);
                            let initial = if logged_in {
                                name.chars().next().unwrap_or('H').to_uppercase().to_string()
                            } else {
                                "G".to_string()
                            };
                            p.text(rect.center(), Align2::CENTER_CENTER, initial, sora(17.0), INK);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(
                                    RichText::new(if logged_in {
                                        name.clone()
                                    } else {
                                        "Tamu".into()
                                    })
                                    .font(sora(15.0))
                                    .color(TEXT),
                                );
                                ui.label(
                                    RichText::new(if logged_in {
                                        "HoloStore Account"
                                    } else {
                                        "Belum masuk"
                                    })
                                    .size(11.0)
                                    .color(TEXT3),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if square_icon_button(
                                    ui,
                                    Icon::Close,
                                    32.0,
                                    10,
                                    Color32::TRANSPARENT,
                                    false,
                                )
                                .clicked()
                                {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(10.0);
                        let sep = ui.available_width();
                        let (r, _) = ui.allocate_exact_size(Vec2::new(sep, 1.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, CornerRadius::ZERO, BORDER);
                        ui.add_space(6.0);
                        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                            let items: [(&str, &str, Icon, Option<Page>, Option<String>, bool); 12] = [
                                ("Beranda", "Halaman utama", Icon::Home, Some(Page::Home), None, false),
                                ("Music", "Cari lagu, playlist, lirik", Icon::Music, Some(Page::Music), Some("BARU".into()), false),
                                (
                                    "Notifikasi",
                                    "Pengumuman & promo",
                                    Icon::Bell,
                                    Some(Page::Notifs),
                                    if unseen > 0 { Some(format!("{unseen}")) } else { None },
                                    true,
                                ),
                                ("Chat CS", "Tanya / kirim foto", Icon::Chat, Some(Page::Chat), None, true),
                                ("Ajak Teman", "Dapat Rp 1.000", Icon::Gift, Some(Page::Referral), None, false),
                                ("Top Pembeli", "Ringkasan transaksi", Icon::Trophy, Some(Page::Testimoni), None, false),
                                ("Pusat Free", "Item gratis", Icon::Sparkle, Some(Page::FreeCenter), None, false),
                                (
                                    "Keranjang",
                                    "Produk pilihanmu",
                                    Icon::Cart,
                                    Some(Page::Cart),
                                    if self.cart_count() > 0 { Some(format!("{}", self.cart_count())) } else { None },
                                    true,
                                ),
                                ("Cek Pesanan", "Lacak status order", Icon::Search, Some(Page::CekOrder), None, false),
                                ("Riwayat", "Semua pembelianmu", Icon::List, Some(Page::History), None, false),
                                ("Wishlist", "Produk favoritmu", Icon::Heart, Some(Page::Wishlist), None, false),
                                ("Request Warna", "Benefit pembeli Bebas Request", Icon::Settings, Some(Page::Warna), None, false),
                            ];
                            for (label, desc, icon, page, badge, danger) in items {
                                if drawer_row(ui, icon, label, desc, badge, danger, width - 32.0)
                                    .clicked()
                                {
                                    if let Some(p) = page {
                                        go = Some(p);
                                    }
                                }
                            }
                            if drawer_row(
                                ui,
                                Icon::Upload,
                                "Formulir Bebas",
                                "Kirim foto referensi",
                                None,
                                false,
                                width - 32.0,
                            )
                            .clicked()
                            {
                                go = Some(Page::Bebas);
                            }
                            ui.add_space(8.0);
                            if logged_in {
                                if drawer_row(
                                    ui,
                                    Icon::User,
                                    "Kelola Akun",
                                    "Nama, password, keluar",
                                    None,
                                    false,
                                    width - 32.0,
                                )
                                .clicked()
                                {
                                    open_account = true;
                                }
                            } else if drawer_row(
                                ui,
                                Icon::User,
                                "Masuk / Daftar",
                                "Pakai email & password",
                                None,
                                false,
                                width - 32.0,
                            )
                            .clicked()
                            {
                                open_auth = true;
                            }
                            if drawer_row(
                                ui,
                                Icon::Send,
                                "Telegram Admin",
                                ADMIN_TG,
                                None,
                                false,
                                width - 32.0,
                            )
                            .clicked()
                            {
                                platform::open_url(&format!(
                                    "https://t.me/{}",
                                    ADMIN_TG.trim_start_matches('@')
                                ));
                                close = true;
                            }
                        });
                    });
                if bg.clicked() && !closing && t > 0.6 {
                    close = true;
                }
            });

        if close {
            self.drawer = false;
        }
        if let Some(p) = go {
            self.go(p);
        }
        if open_auth {
            self.drawer = false;
            self.open_auth(AuthMode::Login);
        }
        if open_account {
            self.drawer = false;
            if let Some(s) = &self.session {
                self.account_name = s.display_name.clone();
            }
            self.account_open = true;
        }
    }

    pub(crate) fn auth_modal(&mut self, ctx: &egui::Context) {
        let t = ctx.animate_bool_with_time_and_easing(
            egui::Id::new("auth_anim"),
            self.auth_open,
            0.28,
            egui::emath::easing::cubic_out,
        );
        if !self.auth_open && t < 0.01 {
            return;
        }
        let closing = !self.auth_open;
        let dim = (t * 150.0) as u8;
        if dim > 0 {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("auth_dim")));
            p.rect_filled(ctx.screen_rect(), CornerRadius::ZERO, Color32::from_black_alpha(dim));
        }
        let mut close = false;
        let mut submit = false;
        let mut switch = false;
        let signup = self.auth_mode == AuthMode::Signup;
        egui::Window::new("auth")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_CENTER, [0.0, (1.0 - t) * 20.0])
            .frame(
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, lerp_color(BORDER2, ACCENT3, t * 0.35)))
                    .corner_radius(22)
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_opacity(t);
                if closing {
                    ui.disable();
                }
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("HOLOSTORE ACCOUNT").font(mono(9.5)).color(TEXT3));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if square_icon_button(
                            ui,
                            Icon::Close,
                            30.0,
                            9,
                            Color32::TRANSPARENT,
                            false,
                        )
                        .clicked()
                        {
                            close = true;
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(if signup { "Daftar akun" } else { "Masuk untuk membeli" })
                        .font(serif(28.0))
                        .color(TEXT),
                );
                ui.label(
                    RichText::new(if signup {
                        "Daftar dengan nama, email, dan password."
                    } else {
                        "Gunakan email dan password akun HoloStore kamu."
                    })
                    .size(12.0)
                    .color(TEXT2),
                );
                ui.add_space(8.0);
                if signup {
                    ui.label(RichText::new("NAMA LENGKAP").font(mono(9.5)).color(TEXT3));
                    text_input(ui, &mut self.auth_name, "Nama kamu", false);
                    ui.add_space(6.0);
                }
                ui.label(RichText::new("EMAIL").font(mono(9.5)).color(TEXT3));
                text_input(ui, &mut self.auth_email, "nama@email.com", false);
                ui.add_space(6.0);
                ui.label(RichText::new("PASSWORD").font(mono(9.5)).color(TEXT3));
                text_input(ui, &mut self.auth_password, "Minimal 8 karakter", true);
                if !self.auth_msg.is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(&self.auth_msg).size(12.0).color(WARNING));
                }
                ui.add_space(10.0);
                let label = if self.auth_busy {
                    "MEMPROSES..."
                } else if signup {
                    "DAFTAR"
                } else {
                    "MASUK"
                };
                if ui
                    .add_enabled(
                        !self.auth_busy,
                        egui::Button::new(RichText::new(label).font(mono(11.0)).color(INK))
                            .fill(Color32::from_rgb(242, 242, 242))
                            .corner_radius(24)
                            .min_size(Vec2::new(ui.available_width(), 46.0)),
                    )
                    .clicked()
                {
                    submit = true;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if signup {
                            "Sudah punya akun?"
                        } else {
                            "Belum punya akun?"
                        })
                        .size(12.0)
                        .color(TEXT2),
                    );
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(if signup { "Masuk" } else { "Daftar" })
                                    .size(12.0)
                                    .color(TEXT),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        switch = true;
                    }
                });
            });

        if close {
            self.auth_open = false;
            self.pending_checkout = false;
        }
        if switch {
            self.auth_msg.clear();
            self.auth_mode = if signup { AuthMode::Login } else { AuthMode::Signup };
        }
        if submit && !self.auth_busy {
            let email = self.auth_email.trim().to_lowercase();
            let pw = self.auth_password.clone();
            let name = self.auth_name.trim().to_string();
            if email.is_empty() || !email.contains('@') {
                self.auth_msg = "Format email tidak valid.".into();
            } else if pw.len() < 6 {
                self.auth_msg = "Password minimal 6 karakter.".into();
            } else if signup && name.is_empty() {
                self.auth_msg = "Nama wajib diisi.".into();
            } else {
                self.auth_busy = true;
                self.auth_msg.clear();
                if signup {
                    self.spawn(move || Msg::Signup(api::signup(&email, &pw, &name)));
                } else {
                    self.spawn(move || Msg::Login(api::login(&email, &pw)));
                }
            }
        }
    }

    pub(crate) fn account_modal(&mut self, ctx: &egui::Context) {
        let t = ctx.animate_bool_with_time_and_easing(
            egui::Id::new("account_anim"),
            self.account_open,
            0.28,
            egui::emath::easing::cubic_out,
        );
        if !self.account_open && t < 0.01 {
            return;
        }
        let closing = !self.account_open;
        let Some(session) = self.session.clone() else {
            self.account_open = false;
            return;
        };
        let dim = (t * 150.0) as u8;
        if dim > 0 {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::new("account_dim")));
            p.rect_filled(ctx.screen_rect(), CornerRadius::ZERO, Color32::from_black_alpha(dim));
        }
        let mut close = false;
        let mut save_name = false;
        let mut save_pw = false;
        let mut logout = false;
        egui::Window::new("account")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_CENTER, [0.0, (1.0 - t) * 20.0])
            .frame(
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, lerp_color(BORDER2, ACCENT3, t * 0.35)))
                    .corner_radius(22)
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_opacity(t);
                if closing {
                    ui.disable();
                }
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("HOLOSTORE ACCOUNT").font(mono(9.5)).color(TEXT3));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if square_icon_button(
                            ui,
                            Icon::Close,
                            30.0,
                            9,
                            Color32::TRANSPARENT,
                            false,
                        )
                        .clicked()
                        {
                            close = true;
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::splat(48.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(
                        rect,
                        CornerRadius::same(14),
                        Color32::from_rgba_unmultiplied(165, 165, 165, 26),
                    );
                    p.rect_stroke(
                        rect,
                        CornerRadius::same(14),
                        Stroke::new(1.0, BORDER2),
                        egui::StrokeKind::Inside,
                    );
                    let initial = session
                        .display_name
                        .chars()
                        .next()
                        .unwrap_or('H')
                        .to_uppercase()
                        .to_string();
                    p.text(rect.center(), Align2::CENTER_CENTER, initial, serif(24.0), ACCENT3);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new(&session.display_name).font(sora(14.0)).color(TEXT));
                        ui.label(RichText::new(&session.email).size(12.0).color(TEXT2));
                        ui.label(
                            RichText::new("MASUK DENGAN EMAIL").font(mono(8.5)).color(TEXT3),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.label(RichText::new("NAMA TAMPILAN").font(mono(9.5)).color(TEXT3));
                text_input(ui, &mut self.account_name, "Nama kamu", false);
                ui.add_space(6.0);
                if pill_btn(ui, "SIMPAN NAMA", true).clicked() {
                    save_name = true;
                }
                ui.add_space(12.0);
                ui.label(RichText::new("UBAH PASSWORD").font(mono(9.5)).color(TEXT3));
                text_input(ui, &mut self.account_pw, "Password baru (min. 8 karakter)", true);
                ui.add_space(6.0);
                if pill_btn(ui, "SIMPAN PASSWORD", true).clicked() {
                    save_pw = true;
                }
                if !self.account_msg.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&self.account_msg)
                            .size(12.0)
                            .color(if self.account_msg_bad { DANGER } else { SUCCESS }),
                    );
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("KELUAR").font(mono(10.5)).color(TEXT))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::new(1.0, BORDER2))
                                .corner_radius(24)
                                .min_size(Vec2::new(ui.available_width(), 44.0)),
                        )
                        .clicked()
                    {
                        logout = true;
                    }
                });
            });

        if close {
            self.account_open = false;
        }
        if logout {
            let s = session.clone();
            std::thread::spawn(move || api::logout(&s));
            self.session = None;
            self.chat_thread = None;
            self.chat_msgs.clear();
            self.save_session();
            self.account_open = false;
            self.go(Page::Home);
            self.toast("Kamu sudah keluar");
            return;
        }
        if save_name {
            let n = self.account_name.trim().to_string();
            if n.is_empty() {
                self.account_msg = "Nama tidak boleh kosong.".into();
                self.account_msg_bad = true;
            } else {
                self.account_msg = "Menyimpan...".into();
                self.account_msg_bad = false;
                let s = session.clone();
                self.spawn(move || {
                    Msg::ProfileUpdated(api::update_user(&s, &serde_json::json!({ "data": { "display_name": n } })))
                });
            }
        }
        if save_pw {
            let pw = self.account_pw.clone();
            if pw.len() < 6 {
                self.account_msg = "Password minimal 6 karakter.".into();
                self.account_msg_bad = true;
            } else {
                self.account_msg = "Menyimpan...".into();
                self.account_msg_bad = false;
                let s = session.clone();
                self.spawn(move || {
                    Msg::ProfileUpdated(api::update_user(&s, &serde_json::json!({ "password": pw })))
                });
            }
        }
    }

    pub(crate) fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some((msg, at)) = self.toast.clone() else {
            return;
        };
        if at.elapsed() > Duration::from_millis(2200) {
            self.toast = None;
            return;
        }
        let e = at.elapsed().as_secs_f32();
        let enter = ease_out_quint((e / 0.20).clamp(0.0, 1.0));
        let leave = ((2200.0 / 1000.0 - e) / 0.26).clamp(0.0, 1.0);
        let alpha = enter.min(leave);
        let y_off = -28.0 + (1.0 - enter) * 26.0;
        egui::Area::new(egui::Id::new("toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, [0.0, y_off])
            .show(ctx, |ui| {
                ui.set_opacity(alpha);
                Frame::new()
                    .fill(Color32::from_rgb(28, 28, 28))
                    .stroke(Stroke::new(1.0, BORDER2))
                    .corner_radius(24)
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.label(RichText::new(format!("✓ {msg}")).size(12.5).color(TEXT));
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

/// One drawer row: icon tile + label + desc + optional badge.
fn drawer_row(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    desc: &str,
    badge: Option<String>,
    danger: bool,
    width: f32,
) -> egui::Response {
    let resp = Frame::new()
        .fill(Color32::TRANSPARENT)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(6, 7))
        .show(ui, |ui| {
            ui.set_width((width - 12.0).max(100.0));
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover());
                let p = ui.painter();
                p.rect_filled(
                    rect,
                    CornerRadius::same(10),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                );
                paint_icon(p, icon, rect.shrink(9.0), ACCENT3);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(label).size(13.5).strong().color(TEXT));
                    ui.label(RichText::new(desc).size(11.0).color(TEXT3));
                });
                if let Some(b) = badge {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let fill = if danger {
                            Color32::from_rgb(220, 72, 72)
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 30)
                        };
                        let col = if danger { Color32::WHITE } else { TEXT };
                        Frame::new()
                            .fill(fill)
                            .corner_radius(24)
                            .inner_margin(Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.label(RichText::new(b).font(mono(9.0)).color(col));
                            });
                    });
                }
            });
        })
        .response;
    let resp = resp.interact(egui::Sense::click());
    let hov = ui.ctx().animate_bool_with_time_and_easing(
        resp.id.with("row_hov"),
        resp.hovered(),
        0.16,
        egui::emath::easing::cubic_out,
    );
    let press = ui.ctx().animate_bool_with_time(resp.id.with("row_press"), resp.is_pointer_button_down_on(), 0.09);
    if hov > 0.001 || press > 0.001 {
        let a = (14.0 * hov + 16.0 * press) as u8;
        ui.painter().rect_filled(
            resp.rect,
            CornerRadius::same(12),
            Color32::from_rgba_unmultiplied(255, 255, 255, a),
        );
    }
    resp
}
