use super::logic::{is_paid_status, is_rejected_status};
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
        ui.label(RichText::new("Cek ringkasan, pilih metode, upload bukti bayar").size(12.0).color(TEXT3));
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
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(PAY_NUMBER).font(sora(18.0)).color(TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("SALIN").size(11.0).color(TEXT))
                                        .fill(CARD)
                                        .stroke(Stroke::new(1.0, BORDER2))
                                        .corner_radius(8),
                                )
                                .clicked()
                            {
                                ui.ctx().copy_text(PAY_NUMBER.to_string());
                                self.toast("Nomor disalin");
                            }
                        });
                    });
                    ui.label(
                        RichText::new(format!(
                            "Transfer Rp {} dulu, lalu upload bukti & klik SUKSEK BAYAR.",
                            format_rp(total)
                        ))
                        .size(11.5)
                        .color(TEXT2),
                    );
                });
            ui.add_space(10.0);
        }

        // ── Bukti pembayaran (wajib) ──
        ui.label(RichText::new("BUKTI PEMBAYARAN").size(10.5).color(TEXT2));
        let busy = self.pay_busy;
        if let Some(proof) = self.proof.clone() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(12)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(tex) = self.proof_preview.clone() {
                        preview_image(ui, &tex, ui.available_width(), 180.0);
                    }
                    ui.label(RichText::new(&proof.name).size(12.0).color(TEXT));
                    ui.label(
                        RichText::new(format!("{} · {}", format_file_size(proof.size), proof.mime))
                            .size(11.0)
                            .color(TEXT3),
                    );
                    ui.add_space(4.0);
                    if ui
                        .add_enabled(
                            !busy,
                            egui::Button::new(RichText::new("HAPUS FOTO").size(11.0).color(DANGER))
                                .fill(CARD2)
                                .stroke(Stroke::new(1.0, BORDER2))
                                .corner_radius(8),
                        )
                        .clicked()
                    {
                        self.proof = None;
                        self.proof_preview = None;
                    }
                });
        } else {
            let resp = Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(12)
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("📷").size(24.0).color(TEXT2));
                        ui.label(
                            RichText::new("PILIH GAMBAR BUKTI")
                                .font(sora(12.5))
                                .color(TEXT),
                        );
                        ui.label(
                            RichText::new("Ambil dari galeri · JPG, PNG, WEBP · Maks 5 MB")
                                .size(11.0)
                                .color(TEXT3),
                        );
                    });
                })
                .response;
            if resp.interact(egui::Sense::click()).clicked() && !busy {
                self.start_pick(PickTarget::Proof);
            }
        }
        if !self.proof_err.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(&self.proof_err).size(11.5).color(DANGER));
        }
        ui.add_space(10.0);

        if self.method.is_some() {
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
        let paid = is_paid_status(&o.status);
        let rejected = is_rejected_status(&o.status);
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
                    "Pesanan + bukti sudah dikirim ke admin."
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
                row(ui, "Status", &status_label(&o.status));
            });
        ui.add_space(8.0);
        if !self.pending_note.is_empty() {
            ui.label(RichText::new(&self.pending_note).size(11.5).color(TEXT2));
        }

        if paid && o.has_bebas {
            ui.add_space(10.0);
            Frame::new()
                .fill(CARD2)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(14)
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("BENEFIT BEBAS REQUEST TERBUKA").font(sora(13.0)).color(TEXT));
                    ui.label(
                        RichText::new("Pilih warna hologram dan kirim foto referensi ke admin.")
                            .size(11.5)
                            .color(TEXT2),
                    );
                    ui.add_space(8.0);
                    if pill_btn(ui, "✨ REQUEST WARNA", true).clicked() {
                        self.add_paid_bebas(&o.order_number, &o.items_text, o.total);
                        self.go(Page::Warna);
                    }
                    ui.add_space(6.0);
                    if pill_btn(ui, "📝 FORMULIR BEBAS", false).clicked() {
                        self.add_paid_bebas(&o.order_number, &o.items_text, o.total);
                        self.go(Page::Bebas);
                    }
                });
        }

        ui.add_space(10.0);
        let tg_url = format!("https://t.me/{}", ADMIN_TG.trim_start_matches('@'));
        if link_btn(ui, "✈ CHAT ADMIN DI TELEGRAM").clicked() {
            platform::open_url(&tg_url);
        }
        ui.add_space(8.0);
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
        ui.label(
            RichText::new("Cari lagu, putar audio, ikuti lirik tersinkron")
                .size(12.0)
                .color(TEXT3),
        );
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
        ui.add_space(8.0);

        // ── Now playing card ──
        if let Some(cur) = self.music_current.clone() {
            let yt_url = format!("https://www.youtube.com/watch?v={}", cur.id);
            Frame::new()
                .fill(CARD2)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(16)
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("SEDANG DIPUTAR").size(9.5).color(TEXT3));
                    ui.label(RichText::new(&cur.title).font(sora(13.5)).color(TEXT));
                    ui.label(RichText::new(&cur.channel).size(11.0).color(TEXT3));
                    ui.add_space(4.0);
                    let status_text = match self.music_state {
                        MusicState::Loading => "Memuat audio...".to_string(),
                        MusicState::Playing => "▶ Memutar".to_string(),
                        MusicState::Paused => "⏸ Dijeda".to_string(),
                        MusicState::Error => "Gagal memutar".to_string(),
                        MusicState::Idle => String::new(),
                    };
                    if !status_text.is_empty() {
                        ui.label(
                            RichText::new(status_text)
                                .size(11.0)
                                .color(if self.music_state == MusicState::Error { DANGER } else { SUCCESS }),
                        );
                    }
                    if !self.music_err_play.is_empty() {
                        ui.label(RichText::new(&self.music_err_play).size(11.0).color(DANGER));
                    }
                    ui.add_space(4.0);
                    if self.music_dur > 0.0 {
                        let mut pos = self.music_pos.clamp(0.0, self.music_dur);
                        let resp = ui.add(
                            egui::Slider::new(&mut pos, 0.0..=self.music_dur)
                                .show_value(false)
                                .trailing_fill(true),
                        );
                        if resp.changed() {
                            self.music_seek(pos);
                        }
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(fmt_music_time(self.music_pos)).size(10.5).color(TEXT3));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(fmt_music_time(self.music_dur)).size(10.5).color(TEXT3));
                            });
                        });
                    } else if self.music_state == MusicState::Loading {
                        ui.label(RichText::new("Menyiapkan audio...").size(11.0).color(TEXT3));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let bw = (ui.available_width() - 16.0) / 3.0;
                        if ui
                            .add_sized(
                                [bw, 40.0],
                                egui::Button::new(RichText::new("⏮").size(15.0).color(TEXT))
                                    .fill(CARD)
                                    .stroke(Stroke::new(1.0, BORDER2))
                                    .corner_radius(11),
                            )
                            .clicked()
                        {
                            self.music_step(-1);
                        }
                        let center = match self.music_state {
                            MusicState::Playing => "⏸",
                            MusicState::Loading => "…",
                            _ => "▶",
                        };
                        if ui
                            .add_sized(
                                [bw, 40.0],
                                egui::Button::new(RichText::new(center).size(15.0).color(INK).strong())
                                    .fill(TEXT)
                                    .corner_radius(11),
                            )
                            .clicked()
                        {
                            self.music_toggle();
                        }
                        if ui
                            .add_sized(
                                [bw, 40.0],
                                egui::Button::new(RichText::new("⏭").size(15.0).color(TEXT))
                                    .fill(CARD)
                                    .stroke(Stroke::new(1.0, BORDER2))
                                    .corner_radius(11),
                            )
                            .clicked()
                        {
                            self.music_step(1);
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let bw = (ui.available_width() - 8.0) / 2.0;
                        let lyr_label = if self.music_lyrics_open { "TUTUP LIRIK" } else { "LIRIK" };
                        if ui
                            .add_sized(
                                [bw, 36.0],
                                egui::Button::new(RichText::new(lyr_label).size(11.5).color(TEXT))
                                    .fill(CARD)
                                    .stroke(Stroke::new(1.0, BORDER2))
                                    .corner_radius(10),
                            )
                            .clicked()
                        {
                            self.music_lyrics_open = !self.music_lyrics_open;
                        }
                        if ui
                            .add_sized(
                                [bw, 36.0],
                                egui::Button::new(RichText::new("BUKA DI YOUTUBE").size(11.5).color(TEXT))
                                    .fill(CARD)
                                    .stroke(Stroke::new(1.0, BORDER2))
                                    .corner_radius(10),
                            )
                            .clicked()
                        {
                            platform::open_url(&yt_url);
                        }
                    });
                });

            if self.music_lyrics_open {
                ui.add_space(8.0);
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(16)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("LIRIK").font(sora(13.0)).color(TEXT));
                            if self.music_lyrics_plain {
                                ui.label(RichText::new("PLAIN").size(9.5).color(TEXT3));
                            } else if !self.music_lyrics.is_empty() {
                                ui.label(RichText::new("SYNC").size(9.5).color(SUCCESS));
                            }
                        });
                        if !self.music_lyrics_status.is_empty() {
                            ui.label(RichText::new(&self.music_lyrics_status).size(11.5).color(TEXT3));
                        }
                        if !self.music_lyrics.is_empty() {
                            let active = self.music_lyric_idx.min(self.music_lyrics.len() - 1);
                            let need_scroll = active != self.music_scroll_idx;
                            let lines = self.music_lyrics.clone();
                            let t = self.music_pos;
                            ScrollArea::vertical()
                                .id_salt("lyrics")
                                .max_height(320.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    for (i, l) in lines.iter().enumerate() {
                                        let is_active = i == active;
                                        let past = i < active;
                                        if is_active {
                                            let lp = if let Some(next) = lines.get(i + 1) {
                                                if lines.len() > 1 && !self.music_lyrics_plain {
                                                    ((t - l.t) / (next.t - l.t).max(0.3)).clamp(0.0, 1.0)
                                                } else {
                                                    ((t - l.t) / 5.0).clamp(0.0, 1.0)
                                                }
                                            } else {
                                                1.0
                                            };
                                            let _ = lp;
                                            Frame::new()
                                                .fill(CARD2)
                                                .corner_radius(10)
                                                .inner_margin(Margin::symmetric(10, 7))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    let resp = ui.label(
                                                        RichText::new(&l.text)
                                                            .size(14.0)
                                                            .strong()
                                                            .color(TEXT),
                                                    );
                                                    if need_scroll {
                                                        ui.scroll_to_rect(resp.rect, Some(Align::Center));
                                                    }
                                                });
                                        } else {
                                            ui.add_space(2.0);
                                            ui.label(
                                                RichText::new(&l.text)
                                                    .size(12.5)
                                                    .color(if past { TEXT3 } else { TEXT2 }),
                                            );
                                            ui.add_space(2.0);
                                        }
                                    }
                                });
                            if need_scroll {
                                self.music_scroll_idx = active;
                            }
                        } else if self.music_lyrics_status.is_empty() {
                            ui.label(
                                RichText::new("Memuat lirik...")
                                    .size(11.5)
                                    .color(TEXT3),
                            );
                        }
                    });
            }
            ui.add_space(12.0);
            ui.label(RichText::new("HASIL PENCARIAN").font(sora(13.0)).color(TEXT2));
            ui.add_space(4.0);
        }

        let results = self.music_results.clone();
        for r in results {
            let is_cur = self
                .music_current
                .as_ref()
                .map(|m| m.id == r.id)
                .unwrap_or(false);
            let resp = Frame::new()
                .fill(if is_cur { CARD2 } else { CARD })
                .stroke(Stroke::new(1.0, if is_cur { TEXT2 } else { BORDER }))
                .corner_radius(12)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if !r.thumbnail.is_empty() {
                            ui.add(
                                egui::Image::new(r.thumbnail.as_str())
                                    .fit_to_exact_size(Vec2::new(52.0, 36.0))
                                    .corner_radius(6),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&r.title).font(sora(12.5)).color(TEXT));
                            ui.label(
                                RichText::new(format!("{} · {}", r.channel, r.duration))
                                    .size(11.0)
                                    .color(TEXT3),
                            );
                        });
                    });
                })
                .response;
            if resp.interact(egui::Sense::click()).clicked() {
                self.music_play(r);
            }
            ui.add_space(6.0);
        }
    }

    pub(crate) fn page_warna(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("✨ REQUEST WARNA").font(sora(17.0)).color(TEXT));
        ui.label(
            RichText::new("Benefit pembeli Bebas Request yang sudah lunas")
                .size(12.0)
                .color(TEXT3),
        );
        ui.add_space(10.0);

        if self.paid_bebas.is_empty() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(16)
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("🔒").size(28.0).color(TEXT2));
                        ui.label(
                            RichText::new("Request Warna masih terkunci")
                                .font(sora(14.0))
                                .color(TEXT),
                        );
                        ui.label(
                            RichText::new(
                                "Request Warna adalah benefit pembelian Bebas Request. Setelah kamu membeli Bebas Request dan pembayarannya dikonfirmasi admin, tab ini terbuka otomatis.",
                            )
                            .size(12.0)
                            .color(TEXT2),
                        );
                    });
                    ui.add_space(10.0);
                    if pill_btn(ui, "LIHAT BEBAS REQUEST", true).clicked() {
                        if let Some(p) = self.products.iter().find(|p| p.is_custom).cloned() {
                            self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                        } else {
                            self.toast("Produk Bebas Request belum termuat");
                        }
                    }
                    ui.add_space(6.0);
                    if pill_btn(ui, "CEK PESANAN", false).clicked() {
                        self.go(Page::CekOrder);
                    }
                });
            return;
        }

        let paid = self.paid_bebas.clone();
        let type_label = if self.warna_type == "fullbody" {
            "Holo Full Body"
        } else {
            "Holo Senjata"
        };
        let cur = warna_color_info(&self.warna_color);

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(16)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Request Warna").font(sora(15.0)).color(TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("✓ Pembayaran lunas")
                                .size(10.5)
                                .color(SUCCESS),
                        );
                    });
                });
                ui.label(
                    RichText::new(format!(
                        "Pilih jenis hologram dan warna yang kamu inginkan. Pilihan tersimpan untuk pesanan {} dan langsung diteruskan ke admin.",
                        self.warna_order
                    ))
                    .size(11.5)
                    .color(TEXT2),
                );

                if paid.len() > 1 {
                    ui.add_space(8.0);
                    ui.label(RichText::new("PESANAN BEBAS REQUEST").size(10.5).color(TEXT2));
                    for p in &paid {
                        let sel = p.order_id == self.warna_order;
                        let label = format!(
                            "{} — {}",
                            p.order_id,
                            if p.items_text.is_empty() { "Bebas Request" } else { &p.items_text }
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(if sel { format!("◉ {label}") } else { format!("○ {label}") })
                                        .size(11.0)
                                        .color(if sel { TEXT } else { TEXT2 }),
                                )
                                .fill(if sel { CARD2 } else { CARD })
                                .stroke(Stroke::new(1.0, if sel { TEXT } else { BORDER }))
                                .corner_radius(9)
                                .min_size(Vec2::new(ui.available_width(), 34.0)),
                            )
                            .clicked()
                        {
                            self.warna_order = p.order_id.clone();
                            self.init_warna();
                        }
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(8.0);
                ui.label(RichText::new("JENIS HOLOGRAM").size(10.5).color(TEXT2));
                ui.horizontal(|ui| {
                    for (val, label) in [("senjata", "Holo Senjata"), ("fullbody", "Holo Full Body")] {
                        let sel = self.warna_type == val;
                        if ui
                            .add_sized(
                                [(ui.available_width() - 6.0) / 2.0, 38.0],
                                egui::Button::new(
                                    RichText::new(label)
                                        .size(12.0)
                                        .color(if sel { INK } else { TEXT })
                                        .strong(),
                                )
                                .fill(if sel { TEXT } else { CARD2 })
                                .stroke(Stroke::new(1.0, BORDER2))
                                .corner_radius(10),
                            )
                            .clicked()
                        {
                            self.warna_type = val.to_string();
                        }
                    }
                });

                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!("BEST SELLER UNTUK {}", type_label.to_uppercase()))
                        .size(10.5)
                        .color(TEXT2),
                );
                for (i, (hex, why)) in warna_best(&self.warna_type).iter().enumerate() {
                    let info = warna_color_info(hex);
                    let sel = self.warna_color.eq_ignore_ascii_case(hex);
                    let resp = Frame::new()
                        .fill(if sel { CARD2 } else { CARD })
                        .stroke(Stroke::new(1.0, if sel { TEXT } else { BORDER }))
                        .corner_radius(12)
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), egui::Sense::hover());
                                ui.painter().rect_filled(rect, 8.0, hex_color(hex));
                                ui.painter().rect_stroke(
                                    rect,
                                    8.0,
                                    Stroke::new(1.0, BORDER2),
                                    egui::StrokeKind::Inside,
                                );
                                ui.vertical(|ui| {
                                    if i == 0 {
                                        ui.label(RichText::new("Best Seller").size(9.0).color(INK).strong()
                                            .background_color(WARNING));
                                    }
                                    ui.label(RichText::new(info.name).font(sora(12.5)).color(TEXT));
                                    ui.label(RichText::new(*why).size(10.5).color(TEXT3));
                                });
                            });
                        })
                        .response;
                    if resp.interact(egui::Sense::click()).clicked() {
                        self.warna_color = info.hex.to_string();
                    }
                    ui.add_space(5.0);
                }

                ui.add_space(6.0);
                ui.label(RichText::new("SEMUA WARNA").size(10.5).color(TEXT2));
                ui.horizontal_wrapped(|ui| {
                    for col in WARNA_COLORS {
                        let sel = self.warna_color.eq_ignore_ascii_case(col.hex);
                        let resp = Frame::new()
                            .fill(if sel { CARD2 } else { CARD })
                            .stroke(Stroke::new(1.0, if sel { TEXT } else { BORDER }))
                            .corner_radius(10)
                            .inner_margin(Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), egui::Sense::hover());
                                    ui.painter().rect_filled(rect, 5.0, hex_color(col.hex));
                                    ui.painter().rect_stroke(
                                        rect,
                                        5.0,
                                        Stroke::new(1.0, BORDER2),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.label(RichText::new(col.name).size(11.0).color(TEXT));
                                });
                            })
                            .response;
                        if resp.interact(egui::Sense::click()).clicked() {
                            self.warna_color = col.hex.to_string();
                        }
                    }
                });

                ui.add_space(8.0);
                ui.label(RichText::new("CATATAN (OPSIONAL)").size(10.5).color(TEXT2));
                ui.add(
                    egui::TextEdit::multiline(&mut self.warna_notes)
                        .hint_text("Contoh: warna utama cyan, aksen putih di ujung laras.")
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .char_limit(300)
                        .font(FontId::new(12.5, FontFamily::Proportional))
                        .text_color(TEXT)
                        .margin(Margin::symmetric(10, 9)),
                );

                ui.add_space(8.0);
                Frame::new()
                    .fill(CARD2)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(12)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 8.0, hex_color(cur.hex));
                            ui.painter().rect_stroke(
                                rect,
                                8.0,
                                Stroke::new(1.0, BORDER2),
                                egui::StrokeKind::Inside,
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!("{} · {}", type_label, cur.name))
                                        .font(sora(12.0))
                                        .color(TEXT),
                                );
                                ui.label(
                                    RichText::new(format!("{} — pilihan tersimpan setelah tekan Simpan.", cur.hex))
                                        .size(10.5)
                                        .color(TEXT3),
                                );
                            });
                        });
                    });

                ui.add_space(10.0);
                let busy = self.warna_saving;
                if ui
                    .add_enabled(
                        !busy,
                        egui::Button::new(
                            RichText::new(if busy { "MENYIMPAN..." } else { "SIMPAN PILIHAN WARNA" })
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
                    self.save_warna();
                }
                if !self.warna_msg.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&self.warna_msg)
                            .size(11.5)
                            .color(if self.warna_msg_bad { DANGER } else { SUCCESS }),
                    );
                }
                ui.add_space(8.0);
                if let Some(saved) = self
                    .warna_saved
                    .iter()
                    .find(|w| w.order_id == self.warna_order)
                    .cloned()
                {
                    Frame::new()
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, SUCCESS))
                        .corner_radius(12)
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new("Pilihan tersimpan").font(sora(12.0)).color(TEXT));
                            let t = if saved.product_type == "fullbody" {
                                "Holo Full Body"
                            } else {
                                "Holo Senjata"
                            };
                            ui.label(
                                RichText::new(format!(
                                    "{} · {} ({}){}",
                                    saved.order_id,
                                    t,
                                    saved.color_name,
                                    if saved.sent { " · terkirim ke admin" } else { " · tersimpan di perangkat" }
                                ))
                                .size(11.0)
                                .color(TEXT2),
                            );
                            if !saved.notes.is_empty() {
                                ui.label(RichText::new(format!("Catatan: {}", saved.notes)).size(11.0).color(TEXT3));
                            }
                        });
                }
                if pill_btn(ui, "Upload foto referensi →", false).clicked() {
                    self.go(Page::Bebas);
                }
            });
    }
}
