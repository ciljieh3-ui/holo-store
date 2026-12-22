use super::*;

impl App {
    pub(crate) fn page_cek_order(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("🔍 CEK STATUS PESANAN").font(sora(17.0)).color(TEXT));
        ui.label(RichText::new("Masukkan kode order & email").size(12.0).color(TEXT3));
        ui.add_space(8.0);
        text_input(ui, &mut self.search_id, "Kode order", false);
        text_input(ui, &mut self.search_email, "Email checkout", false);
        ui.add_space(6.0);
        let busy = self.search_busy;
        if ui
            .add_enabled(
                !busy,
                egui::Button::new(
                    RichText::new(if busy { "MENCARI..." } else { "CEK STATUS" })
                        .size(12.5)
                        .color(INK)
                        .strong(),
                )
                .fill(TEXT)
                .corner_radius(12)
                .min_size(Vec2::new(ui.available_width(), 42.0)),
            )
            .clicked()
        {
            let oid = self.search_id.trim().to_string();
            let em = self.search_email.trim().to_string();
            if oid.is_empty() || em.is_empty() {
                self.toast("Isi kode pesanan dan email");
            } else {
                self.search_busy = true;
                self.search_result = None;
                self.search_err.clear();
                let token = self.token();
                self.spawn(move || Msg::SearchOrder(api::search_order(&oid, &em, token.as_deref())));
            }
        }
        ui.add_space(10.0);
        if !self.search_err.is_empty() {
            ui.label(
                RichText::new(format!("Gagal memeriksa pesanan: {}", self.search_err))
                    .size(12.0)
                    .color(DANGER),
            );
        }
        if self.search_busy {
            ui.label(RichText::new("Mencari...").size(12.5).color(TEXT2));
        } else if let Some(o) = self.search_result.clone() {
            order_card(ui, &o);
        }
    }

    pub(crate) fn page_history(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("📋 RIWAYAT PEMBELIAN").font(sora(17.0)).color(TEXT));
        ui.label(RichText::new("Semua pesanan kamu (di perangkat ini)").size(12.0).color(TEXT3));
        ui.add_space(10.0);
        if self.history.is_empty() {
            empty_box(ui, "📋", "BELUM ADA RIWAYAT");
            return;
        }
        let list = self.history.clone();
        for h in list {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(14)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&h.id).font(sora(13.0)).color(TEXT));
                    ui.label(RichText::new(format!("Produk: {}", h.items_text)).size(12.0).color(TEXT2));
                    ui.label(
                        RichText::new(format!("Total: Rp {} · {}", format_rp(h.total), h.method))
                            .size(12.0)
                            .color(TEXT2),
                    );
                });
            ui.add_space(8.0);
        }
    }

    pub(crate) fn page_referral(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("🎁 AJAK TEMAN").font(sora(17.0)).color(TEXT));
        ui.label(RichText::new("Bagikan kode, dapat Rp 1.000 tiap teman beli").size(12.0).color(TEXT3));
        ui.add_space(10.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("KODE REFERRAL KAMU").size(10.5).color(TEXT3));
                let code = referral_code(&self.display_name());
                ui.label(RichText::new(if code.is_empty() { "-".into() } else { code }).font(sora(20.0)).color(TEXT));
                ui.add_space(8.0);
                ui.label(
                    RichText::new("FITUR REFERRAL SEDANG DINONAKTIFKAN")
                        .size(12.0)
                        .color(WARNING),
                );
            });
    }

    pub(crate) fn page_payment(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Cart);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("💳 KONFIRMASI PESANAN").font(sora(17.0)).color(TEXT));
        ui.label(RichText::new("Cek ringkasan lalu pilih metode pembayaran").size(12.0).color(TEXT3));
        ui.add_space(10.0);

        let items = self.checkout.clone();
        let sub = self.subtotal(&items);
        let disc = self.discount(&items);
        let total = (sub - disc).max(0);
        let items_text = self.items_text(&items);
        let name = self.display_name();
        let email = self.buyer_email.clone();

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                row(ui, "Atas Nama", &name);
                row(ui, "Produk", &items_text);
                row(ui, "Email", &email);
                row(ui, "Subtotal", &format!("Rp {}", format_rp(sub)));
                if disc > 0 {
                    row(ui, "Voucher", &format!("− Rp {}", format_rp(disc)));
                }
                row(ui, "Total Bayar", &format!("Rp {}", format_rp(total)));
            });
        ui.add_space(10.0);

        ui.label(RichText::new("KODE VOUCHER").size(10.5).color(TEXT2));
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 86.0).max(120.0);
            ui.allocate_ui_with_layout(Vec2::new(w, 38.0), Layout::left_to_right(Align::Center), |ui| {
                text_input(ui, &mut self.voucher_input, "Kode voucher...", false);
            });
            if ui
                .add_sized(
                    [78.0, 36.0],
                    egui::Button::new(RichText::new("PAKAI").size(12.0).color(INK).strong())
                        .fill(TEXT)
                        .corner_radius(11),
                )
                .clicked()
            {
                self.apply_voucher();
            }
        });
        if !self.voucher_msg.is_empty() {
            ui.label(
                RichText::new(&self.voucher_msg)
                    .size(11.5)
                    .color(if self.voucher_msg_bad { DANGER } else { SUCCESS }),
            );
        }
        ui.add_space(10.0);

        ui.label(RichText::new("METODE PEMBAYARAN").size(10.5).color(TEXT2));
        for (pm, sub_label) in [
            ("DANA", "Transfer ke nomor DANA"),
            ("OVO", "Transfer ke nomor OVO"),
            ("GoPay", "Transfer ke nomor GoPay"),
        ] {
            let selected = self.method == Some(pm);
            let resp = Frame::new()
                .fill(if selected { CARD2 } else { CARD })
                .stroke(Stroke::new(1.0, if selected { TEXT } else { BORDER }))
                .corner_radius(12)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if selected { "◉" } else { "○" })
                                .size(16.0)
                                .color(if selected { TEXT } else { TEXT3 }),
                        );
                        ui.vertical(|ui| {
                            ui.label(RichText::new(pm).font(sora(13.0)).color(TEXT));
                            ui.label(RichText::new(sub_label).size(11.0).color(TEXT3));
                        });
                    });
                })
                .response;
            if resp.interact(egui::Sense::click()).clicked() {
                self.method = Some(pm);
            }
            ui.add_space(6.0);
        }

        if let Some(m) = self.method {
            ui.add_space(4.0);
            Frame::new()
                .fill(CARD2)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(12)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(format!("Nomor Tujuan Transfer ({m})")).size(11.0).color(TEXT2));
                    ui.label(RichText::new(PAY_NUMBER).font(sora(18.0)).color(TEXT));
                    ui.label(
                        RichText::new(format!(
                            "Transfer Rp {} dulu, lalu kirim bukti ke admin Telegram {}.",
                            format_rp(total),
                            ADMIN_TG
                        ))
                        .size(11.5)
                        .color(TEXT2),
                    );
                });
            ui.add_space(10.0);
            let busy = self.pay_busy;
            if ui
                .add_enabled(
                    !busy,
                    egui::Button::new(
                        RichText::new(if busy { "MEMPROSES..." } else { "✓ SUKSEK BAYAR" })
                            .size(13.0)
                            .color(INK)
                            .strong(),
                    )
                    .fill(TEXT)
                    .corner_radius(12)
                    .min_size(Vec2::new(ui.available_width(), 44.0)),
                )
                .clicked()
            {
                self.submit_payment();
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new("Catatan: upload foto bukti belum ada di app native. Setelah pesanan dibuat, kirim screenshot transfer ke admin lewat Telegram.")
                    .size(11.0)
                    .color(WARNING),
            );
        }
    }

    pub(crate) fn page_pending(&mut self, ui: &mut egui::Ui) {
        let Some(o) = self.active_order.clone() else {
            ui.label(RichText::new("Belum ada pesanan aktif.").color(TEXT2));
            if pill_btn(ui, "KEMBALI KE BERANDA", true).clicked() {
                self.go(Page::Home);
            }
            return;
        };
        let st = o.status.to_lowercase();
        let paid = st.contains("paid") || st.contains("success") || st.contains("approve") || st.contains("confirm") || st.contains("complete");
        let rejected = st.contains("reject") || st.contains("cancel");
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(if paid { "✓" } else if rejected { "✕" } else { "⏳" }).size(44.0).color(if paid { SUCCESS } else if rejected { DANGER } else { WARNING }));
            ui.label(
                RichText::new(if paid {
                    "PEMBAYARAN BERHASIL!"
                } else if rejected {
                    "PESANAN DITOLAK"
                } else {
                    "MENUNGGU KONFIRMASI"
                })
                .font(sora(19.0))
                .color(if rejected { DANGER } else { TEXT }),
            );
            ui.label(
                RichText::new(if paid {
                    "Terima kasih! Pesanan sedang diproses admin."
                } else if rejected {
                    "Admin menolak pesanan ini. Hubungi admin untuk info lanjut."
                } else {
                    "Pesanan sudah dibuat. Kirim bukti bayar ke admin."
                })
                .size(12.5)
                .color(TEXT2),
            );
        });
        ui.add_space(10.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("KODE ORDER").size(10.0).color(TEXT3));
                ui.label(RichText::new(&o.order_number).font(sora(21.0)).color(TEXT));
                ui.add_space(8.0);
                row(ui, "Nama", &o.name);
                row(ui, "Email", &o.email);
                row(ui, "Produk", &o.items_text);
                row(ui, "Metode", &o.method);
                row(ui, "Total", &format!("Rp {}", format_rp(o.total)));
                row(ui, "Status", &o.status);
            });
        ui.add_space(8.0);
        if !self.pending_note.is_empty() {
            ui.label(RichText::new(&self.pending_note).size(11.5).color(TEXT2));
        }
        ui.label(
            RichText::new(format!("Admin Telegram: {ADMIN_TG} (salin manual ke Telegram)"))
                .size(11.5)
                .color(WARNING),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let bw = (ui.available_width() - 8.0) / 2.0;
            if ui
                .add_sized(
                    [bw, 40.0],
                    egui::Button::new(RichText::new("🔄 CEK STATUS").size(12.0).color(TEXT))
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER2))
                        .corner_radius(11),
                )
                .clicked()
            {
                self.refresh_order_status();
                self.toast("Memeriksa status...");
            }
            if ui
                .add_sized(
                    [bw, 40.0],
                    egui::Button::new(RichText::new("🏠 BERANDA").size(12.0).color(INK).strong())
                        .fill(TEXT)
                        .corner_radius(11),
                )
                .clicked()
            {
                self.go(Page::Home);
            }
        });
    }

    pub(crate) fn page_music(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("🎵 MUSIC").font(sora(17.0)).color(TEXT));
        ui.label(RichText::new("Cari lagu lewat API HoloStore").size(12.0).color(TEXT3));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 86.0).max(120.0);
            ui.allocate_ui_with_layout(Vec2::new(w, 38.0), Layout::left_to_right(Align::Center), |ui| {
                text_input(ui, &mut self.music_query, "Cari musik...", false);
            });
            let busy = self.music_busy;
            if ui
                .add_enabled(
                    !busy,
                    egui::Button::new(RichText::new(if busy { "..." } else { "Cari" }).size(12.0).color(INK).strong())
                        .fill(TEXT)
                        .corner_radius(11)
                        .min_size(Vec2::new(78.0, 36.0)),
                )
                .clicked()
            {
                let q = self.music_query.trim().to_string();
                if q.is_empty() {
                    self.toast("Tulis judul lagu dulu");
                } else {
                    self.music_busy = true;
                    self.music_err.clear();
                    self.spawn(move || Msg::Music(api::music_search(&q)));
                }
            }
        });
        if !self.music_err.is_empty() {
            ui.label(RichText::new(&self.music_err).size(12.0).color(DANGER));
        }
        ui.label(
            RichText::new("Pemutar YouTube tidak bisa berjalan tanpa WebView. Hasil pencarian tampil di sini; putar lagu lewat aplikasi YouTube.")
                .size(11.0)
                .color(WARNING),
        );
        ui.add_space(8.0);
        let results = self.music_results.clone();
        for r in results {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(12)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&r.title).font(sora(12.5)).color(TEXT));
                    ui.label(
                        RichText::new(format!("{} · {}", r.channel, r.duration))
                            .size(11.0)
                            .color(TEXT3),
                    );
                    ui.label(
                        RichText::new(format!("https://www.youtube.com/watch?v={}", r.id))
                            .size(11.0)
                            .color(WARNING),
                    );
                });
            ui.add_space(6.0);
        }
    }

    pub(crate) fn page_warna(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("✨ REQUEST WARNA").font(sora(17.0)).color(TEXT));
        ui.label(RichText::new("Benefit pembeli Bebas Request yang sudah lunas").size(12.0).color(TEXT3));
        ui.add_space(10.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Formulir pilih warna dan unggah foto referensi belum tersedia di app native. Gunakan website HoloStore untuk mengirim request warna.")
                        .size(12.5)
                        .color(TEXT2),
                );
                ui.add_space(6.0);
                ui.label(RichText::new(api::SITE_URL).size(11.5).color(WARNING));
            });
    }
}

