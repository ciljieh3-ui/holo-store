use super::*;

impl App {
    pub(crate) fn page_wishlist(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("❤ WISHLIST SAYA").font(sora(18.0)).color(TEXT));
        ui.add_space(8.0);
        let wish = self.wishlist.clone();
        let items: Vec<Product> = wish
            .iter()
            .filter_map(|k| Self::product_by_key(&self.products, k).cloned())
            .collect();
        if items.is_empty() {
            empty_box(ui, "❤", "WISHLIST KOSONG");
            return;
        }
        for p in items {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(14)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("◆").size(20.0).color(TEXT));
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&p.name).font(sora(13.5)).color(TEXT));
                            ui.label(
                                RichText::new(format!("Rp {}", format_rp(p.price)))
                                    .size(12.0)
                                    .color(TEXT2),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("♥").size(16.0).color(DANGER))
                                        .frame(false),
                                )
                                .clicked()
                            {
                                self.toggle_wishlist(&p.key);
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("+ CART").size(11.0).color(INK).strong())
                                        .fill(TEXT)
                                        .corner_radius(9),
                                )
                                .clicked()
                            {
                                self.add_to_cart(&p.key);
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }
    }

    pub(crate) fn page_testimoni(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("🏆 Top Pembeli").font(sora(18.0)).color(TEXT));
        ui.label(RichText::new("Ringkasan transaksi bulan ini").size(12.0).color(TEXT3));
        ui.add_space(10.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Data Top Pembeli dihitung server dari transaksi terverifikasi. Versi native belum menampilkan peringkat.")
                        .size(12.5)
                        .color(TEXT2),
                );
            });
    }

    pub(crate) fn page_notifs(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("🔔 NOTIFIKASI").font(sora(18.0)).color(TEXT));
        ui.label(RichText::new("Semua pengumuman & promo dari admin").size(12.0).color(TEXT3));
        ui.add_space(10.0);
        if self.broadcasts.is_empty() {
            empty_box(ui, "🔔", "BELUM ADA NOTIFIKASI");
            return;
        }
        let list = self.broadcasts.clone();
        for n in list {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(14)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&n.title).font(sora(13.5)).color(TEXT));
                    ui.label(RichText::new(short_date(&n.created_at)).size(11.0).color(TEXT3));
                    ui.add_space(4.0);
                    ui.label(RichText::new(&n.message).size(12.5).color(TEXT2));
                    if !n.cta_url.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                if n.cta_label.is_empty() { "Buka Link" } else { &n.cta_label },
                                n.cta_url
                            ))
                            .size(11.5)
                            .color(WARNING),
                        );
                    }
                });
            ui.add_space(8.0);
        }
    }

    pub(crate) fn page_free(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("PUSAT FREE").font(sora(18.0)).color(TEXT));
        ui.label(RichText::new("Kumpulan item, link, dan bonus gratis dari admin").size(12.0).color(TEXT3));
        ui.add_space(10.0);
        if self.free_loading {
            ui.label(RichText::new("Memuat...").size(12.5).color(TEXT2));
            return;
        }
        if self.free_items.is_empty() {
            empty_box(ui, "🎁", "BELUM ADA ITEM GRATIS");
            return;
        }
        let list = self.free_items.clone();
        for it in list {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(14)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(format!("✦ GRATIS · {}", it.title)).font(sora(13.0)).color(TEXT));
                    ui.label(RichText::new(short_date(&it.created_at)).size(11.0).color(TEXT3));
                    if !it.link_url.is_empty() {
                        ui.label(
                            RichText::new(format!("Link: {}", it.link_url))
                                .size(11.5)
                                .color(WARNING),
                        );
                    }
                });
            ui.add_space(8.0);
        }
    }

    pub(crate) fn page_chat(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("💬 Customer Service").font(sora(17.0)).color(TEXT));
        ui.label(RichText::new("● Agen online 24 jam").size(11.5).color(SUCCESS));
        ui.add_space(8.0);
        if self.session.is_none() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(14)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Masuk dulu untuk chat dengan admin.").size(12.5).color(TEXT2));
                    ui.add_space(8.0);
                    if pill_btn(ui, "MASUK", true).clicked() {
                        self.open_auth(AuthMode::Login);
                    }
                });
            return;
        }
        if self.chat_loading && self.chat_msgs.is_empty() {
            ui.label(RichText::new("Menghubungkan chat...").size(12.5).color(TEXT2));
        }
        if let Some(err) = self.chat_err.clone() {
            ui.label(RichText::new(format!("Chat bermasalah: {err}")).size(12.0).color(DANGER));
        }
        let msgs = self.chat_msgs.clone();
        if msgs.is_empty() && !self.chat_loading {
            ui.label(
                RichText::new("Halo! Ada yang bisa dibantu? Tanyakan produk atau kirim kebutuhan pesananmu.")
                    .size(12.5)
                    .color(TEXT2),
            );
        }
        for m in &msgs {
            let admin = m.sender == "admin";
            ui.horizontal(|ui| {
                if admin {
                    Frame::new()
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(12)
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_max_width(ui.available_width() * 0.82);
                            ui.label(RichText::new(&m.body).size(12.5).color(TEXT));
                            if m.image_path.is_some() {
                                ui.label(RichText::new("📷 foto").size(11.0).color(TEXT3));
                            }
                        });
                } else {
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        Frame::new()
                            .fill(TEXT)
                            .corner_radius(12)
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_max_width(ui.available_width() * 0.82);
                                ui.label(RichText::new(&m.body).size(12.5).color(INK));
                                if m.image_path.is_some() {
                                    ui.label(RichText::new("📷 foto").size(11.0).color(TEXT3));
                                }
                            });
                    });
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 76.0).max(120.0);
            ui.allocate_ui_with_layout(
                Vec2::new(w, 40.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    text_input(ui, &mut self.chat_input, "Ketik pesan...", false);
                },
            );
            let send_label = if self.chat_sending { "..." } else { "Kirim" };
            if ui
                .add_sized(
                    [68.0, 38.0],
                    egui::Button::new(RichText::new(send_label).size(12.0).color(INK).strong())
                        .fill(TEXT)
                        .corner_radius(11),
                )
                .clicked()
            {
                self.send_chat();
            }
        });
        ui.label(
            RichText::new("Kirim foto belum tersedia di app native. Gunakan website atau Telegram admin.")
                .size(10.5)
                .color(TEXT3),
        );
    }
}
