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
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(12, 6)))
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
                        Vec2::new(cw, 40.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            if icon_btn(ui, "☰", 38.0).clicked() {
                                self.drawer = true;
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("◆ HOLOSTORE")
                                            .font(sora(15.0))
                                            .color(TEXT),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                self.go(Page::Home);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let chip = if logged_in {
                                    format!("👤 {}", first_word(&name))
                                } else {
                                    "Masuk".to_string()
                                };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(chip).size(12.0).color(TEXT),
                                        )
                                        .fill(CARD2)
                                        .stroke(Stroke::new(1.0, BORDER2))
                                        .corner_radius(18),
                                    )
                                    .clicked()
                                {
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
                                let cart_label = if cart_count > 0 {
                                    format!("🛒{}", cart_count)
                                } else {
                                    "🛒".to_string()
                                };
                                if icon_btn(ui, &cart_label, 40.0).clicked() {
                                    self.go(Page::Cart);
                                }
                                let bell = if unseen > 0 {
                                    format!("🔔{}", unseen)
                                } else {
                                    "🔔".to_string()
                                };
                                if icon_btn(ui, &bell, 40.0).clicked() {
                                    self.go(Page::Notifs);
                                }
                            });
                        },
                    );
                });
            });
    }

    pub(crate) fn drawer_ui(&mut self, ctx: &egui::Context) {
        if !self.drawer {
            return;
        }
        let screen = ctx.screen_rect().width();
        let width = (screen * 0.82).clamp(260.0, 360.0);
        let logged_in = self.session.is_some();
        let name = self.display_name();
        let mut go: Option<Page> = None;
        let mut open_auth = false;
        let mut open_account = false;
        let mut close = false;
        egui::SidePanel::left("drawer")
            .resizable(false)
            .exact_width(width)
            .frame(Frame::new().fill(CARD).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                if cfg!(target_os = "android") {
                    ui.add_space(24.0);
                }
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if logged_in { first_word(&name) } else { "Tamu".into() })
                            .font(sora(17.0))
                            .color(TEXT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_btn(ui, "✕", 34.0).clicked() {
                            close = true;
                        }
                    });
                });
                ui.label(
                    RichText::new(if logged_in {
                        "Kelola akun lewat tombol di bawah"
                    } else {
                        "Belum masuk"
                    })
                    .size(11.5)
                    .color(TEXT3),
                );
                ui.add_space(8.0);
                ui.separator();
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for (label, desc, page) in [
                        ("🏠 Beranda", "Halaman utama", Page::Home),
                        ("🎵 Music", "Cari lagu & lirik", Page::Music),
                        ("🔔 Notifikasi", "Pengumuman & promo", Page::Notifs),
                        ("💬 Chat CS", "Tanya admin", Page::Chat),
                        ("🏆 Top Pembeli", "Ringkasan transaksi", Page::Testimoni),
                        ("🎁 Pusat Free", "Item gratis", Page::FreeCenter),
                        ("🛒 Keranjang", "Produk pilihanmu", Page::Cart),
                        ("🔍 Cek Pesanan", "Lacak status order", Page::CekOrder),
                        ("📋 Riwayat", "Semua pembelianmu", Page::History),
                        ("❤ Wishlist", "Produk favoritmu", Page::Wishlist),
                        ("💎 Ajak Teman", "Kode referral", Page::Referral),
                        ("✨ Request Warna", "Benefit Bebas Request", Page::Warna),
                        ("🎁 Formulir Bebas", "Kirim foto referensi", Page::Bebas),
                    ] {
                        if drawer_item(ui, label, desc, width - 28.0).clicked() {
                            go = Some(page);
                        }
                    }
                    ui.add_space(6.0);
                    ui.separator();
                    if logged_in {
                        if drawer_item(ui, "⚙ Kelola Akun", "Nama, password, keluar", width - 28.0)
                            .clicked()
                        {
                            open_account = true;
                        }
                    } else if drawer_item(ui, "→ Masuk / Daftar", "Pakai email & password", width - 28.0)
                        .clicked()
                    {
                        open_auth = true;
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!("Admin Telegram: {ADMIN_TG}"))
                            .size(11.0)
                            .color(TEXT3),
                    );
                    if drawer_item(ui, "✈ Buka Telegram Admin", "Chat langsung di browser/Telegram", width - 28.0).clicked() {
                        platform::open_url(&format!("https://t.me/{}", ADMIN_TG.trim_start_matches('@')));
                        self.drawer = false;
                    }
                });
            });

        // The drawer closes with the ✕ button or by picking a menu item.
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
        if !self.auth_open {
            return;
        }
        let mut close = false;
        let mut submit = false;
        let mut switch = false;
        let signup = self.auth_mode == AuthMode::Signup;
        egui::Window::new("auth")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER2))
                    .corner_radius(20)
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("HOLOSTORE ACCOUNT").size(10.0).color(TEXT3));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_btn(ui, "✕", 30.0).clicked() {
                            close = true;
                        }
                    });
                });
                ui.label(
                    RichText::new(if signup { "Daftar akun" } else { "Masuk untuk membeli" })
                        .font(sora(20.0))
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
                    ui.label(RichText::new("NAMA LENGKAP").size(10.5).color(TEXT2));
                    text_input(ui, &mut self.auth_name, "Nama kamu", false);
                    ui.add_space(6.0);
                }
                ui.label(RichText::new("EMAIL").size(10.5).color(TEXT2));
                text_input(ui, &mut self.auth_email, "nama@email.com", false);
                ui.add_space(6.0);
                ui.label(RichText::new("PASSWORD").size(10.5).color(TEXT2));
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
                        egui::Button::new(RichText::new(label).color(INK).strong().size(13.0))
                            .fill(TEXT)
                            .corner_radius(12)
                            .min_size(Vec2::new(ui.available_width(), 42.0)),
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
        if !self.account_open {
            return;
        }
        let Some(session) = self.session.clone() else {
            self.account_open = false;
            return;
        };
        let mut close = false;
        let mut save_name = false;
        let mut save_pw = false;
        let mut logout = false;
        egui::Window::new("account")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER2))
                    .corner_radius(20)
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("HOLOSTORE ACCOUNT").size(10.0).color(TEXT3));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_btn(ui, "✕", 30.0).clicked() {
                            close = true;
                        }
                    });
                });
                ui.label(RichText::new("Kelola Akun").font(sora(20.0)).color(TEXT));
                ui.label(
                    RichText::new(format!("{} · {}", session.display_name, session.email))
                        .size(12.0)
                        .color(TEXT2),
                );
                ui.add_space(10.0);
                ui.label(RichText::new("NAMA TAMPILAN").size(10.5).color(TEXT2));
                text_input(ui, &mut self.account_name, "Nama kamu", false);
                if pill_btn(ui, "SIMPAN NAMA", true).clicked() {
                    save_name = true;
                }
                ui.add_space(10.0);
                ui.label(RichText::new("UBAH PASSWORD").size(10.5).color(TEXT2));
                text_input(ui, &mut self.account_pw, "Password baru (min. 6 karakter)", true);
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
                            egui::Button::new(RichText::new("KELUAR").size(12.0).color(DANGER))
                                .fill(CARD2)
                                .stroke(Stroke::new(1.0, BORDER2))
                                .corner_radius(12),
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
        egui::Area::new(egui::Id::new("toast"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -28.0])
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgb(32, 32, 32))
                    .stroke(Stroke::new(1.0, BORDER2))
                    .corner_radius(12)
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.label(RichText::new(format!("✓ {msg}")).size(12.5).color(TEXT));
                    });
            });
        ctx.request_repaint_after(Duration::from_millis(200));
    }
}
