use super::logic::{is_paid_status, is_rejected_status};
use super::*;

impl App {
    pub(crate) fn page_cek_order(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Search),
            "CEK STATUS PESANAN",
            "Masukkan kode order & email",
        );
        let w = ui.available_width();
        text_input(ui, &mut self.search_id, "Kode order", false);
        ui.add_space(4.0);
        text_input(ui, &mut self.search_email, "Email checkout", false);
        ui.add_space(10.0);
        let busy = self.search_busy;
        if btn_pill(
            ui,
            if busy { "MENCARI..." } else { "CEK STATUS" },
            Some(Icon::Search),
            BtnKind::Primary,
            w,
            46.0,
        )
        .clicked()
            && !busy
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
        ui.add_space(12.0);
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
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::List),
            "RIWAYAT PEMBELIAN",
            "Semua pesanan kamu (di perangkat ini)",
        );
        if self.history.is_empty() {
            empty_box(
                ui,
                Icon::List,
                "BELUM ADA RIWAYAT",
                "Pesanan yang kamu buat akan muncul di sini.",
            );
            return;
        }
        let list = self.history.clone();
        for h in list {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(18)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&h.id).font(mono(10.5)).color(TEXT3));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("Rp {}", format_rp(h.total)))
                                    .font(sora(12.5))
                                    .color(TEXT),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(&h.items_text).size(13.5).strong().color(TEXT));
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!("Metode: {}", h.method))
                            .size(11.5)
                            .color(TEXT2),
                    );
                });
            ui.add_space(9.0);
        }
    }

    pub(crate) fn page_referral(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Gift),
            "AJAK TEMAN",
            "Bagikan kode, dapat Rp 1.000 tiap teman beli",
        );
        let code = referral_code(&self.display_name());
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER2))
            .corner_radius(22)
            .inner_margin(Margin::same(22))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("KODE REFERRAL KAMU")
                            .font(mono(9.0))
                            .color(TEXT3),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(if code.is_empty() { "-".into() } else { code })
                            .font(mono(24.0))
                            .color(TEXT),
                    );
                    ui.add_space(14.0);
                    Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(245, 158, 11, 22))
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(245, 158, 11, 80)))
                        .corner_radius(24)
                        .inner_margin(Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("FITUR REFERRAL SEDANG DINONAKTIFKAN")
                                    .size(10.0)
                                    .strong()
                                    .color(WARNING),
                            );
                        });
                });
            });
    }

    pub(crate) fn page_payment(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Cart);
        }
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Card),
            "KONFIRMASI PESANAN",
            "Cek ringkasan, pilih metode, upload bukti bayar",
        );

        let items = self.checkout.clone();
        let sub = self.subtotal(&items);
        let disc = self.discount(&items);
        let total = (sub - disc).max(0);
        let items_text = self.items_text(&items);
        let name = self.display_name();
        let email = self.buyer_email.clone();

        // ── Ringkasan pesanan ──
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(18)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                row(ui, "Atas Nama", &name);
                row(ui, "Produk", &items_text);
                row(ui, "Email", &email);
                row(ui, "Subtotal", &format!("Rp {}", format_rp(sub)));
                if disc > 0 {
                    row(ui, "Voucher", &format!("− Rp {}", format_rp(disc)));
                }
                let (line, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, BORDER);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Total Bayar").size(12.5).color(TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Rp {}", format_rp(total)))
                                .font(serif(23.0))
                                .color(TEXT),
                        );
                    });
                });
            });
        ui.add_space(18.0);

        // ── Voucher ──
        form_label(ui, "KODE VOUCHER");
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 88.0).max(120.0);
            ui.allocate_ui_with_layout(
                Vec2::new(w, 42.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    text_input(ui, &mut self.voucher_input, "Kode voucher...", false);
                },
            );
            if btn_pill(ui, "PAKAI", None, BtnKind::Primary, 80.0, 42.0).clicked() {
                self.apply_voucher();
            }
        });
        if !self.voucher_msg.is_empty() {
            ui.add_space(4.0);
            ui.label(
                RichText::new(&self.voucher_msg)
                    .size(11.5)
                    .color(if self.voucher_msg_bad { DANGER } else { SUCCESS }),
            );
        }
        ui.add_space(14.0);

        // ── Metode pembayaran ──
        form_label(ui, "METODE PEMBAYARAN");
        for (pm, sub_label, ini) in [
            ("DANA", "Transfer ke nomor DANA", "DA"),
            ("OVO", "Transfer ke nomor OVO", "OV"),
            ("GoPay", "Transfer ke nomor GoPay", "GP"),
        ] {
            let selected = self.method == Some(pm);
            let resp = Frame::new()
                .fill(if selected { CARD2 } else { CARD })
                .stroke(Stroke::new(
                    1.0,
                    if selected {
                        Color32::from_rgba_unmultiplied(165, 165, 165, 115)
                    } else {
                        BORDER
                    },
                ))
                .corner_radius(18)
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let (rrect, _) =
                            ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                        let p = ui.painter();
                        p.circle_stroke(rrect.center(), 8.0, Stroke::new(1.0, TEXT3));
                        if selected {
                            p.circle_filled(rrect.center(), 5.0, TEXT);
                        }
                        Frame::new()
                            .fill(CARD2)
                            .stroke(Stroke::new(1.0, BORDER))
                            .corner_radius(10)
                            .inner_margin(Margin::symmetric(9, 7))
                            .show(ui, |ui| {
                                ui.label(RichText::new(ini).font(mono(10.5)).color(ACCENT3));
                            });
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(RichText::new(pm).font(sora(13.5)).color(TEXT));
                            ui.label(RichText::new(sub_label).size(11.5).color(TEXT3));
                        });
                    });
                })
                .response;
            if resp.interact(egui::Sense::click()).clicked() {
                self.method = Some(pm);
            }
            ui.add_space(8.0);
        }

        if let Some(m) = self.method {
            ui.add_space(4.0);
            Frame::new()
                .fill(CARD2)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(18)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!("NOMOR TUJUAN TRANSFER ({m})"))
                            .font(mono(9.0))
                            .color(TEXT3),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(PAY_NUMBER).font(mono(18.0)).color(TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if btn_pill(ui, "COPY", None, BtnKind::Soft, 72.0, 34.0).clicked() {
                                ui.ctx().copy_text(PAY_NUMBER.to_string());
                                self.toast("Nomor disalin");
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "Transfer Rp {} dulu, lalu upload bukti & klik SUKSEK BAYAR.",
                            format_rp(total)
                        ))
                        .size(11.5)
                        .color(TEXT2),
                    );
                });
            ui.add_space(14.0);
        }

        // ── Bukti pembayaran (wajib) ──
        form_label(ui, "BUKTI PEMBAYARAN");
        let busy = self.pay_busy;
        if let Some(proof) = self.proof.clone() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(18)
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(tex) = self.proof_preview.clone() {
                        preview_image(ui, &tex, ui.available_width(), 180.0);
                        ui.add_space(8.0);
                    }
                    ui.horizontal(|ui| {
                        if let Some(tex) = self.proof_preview.clone() {
                            ui.add(
                                egui::Image::new((tex.id(), Vec2::splat(48.0)))
                                    .corner_radius(9),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&proof.name).size(12.0).strong().color(TEXT));
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    format_file_size(proof.size),
                                    proof.mime
                                ))
                                .size(11.0)
                                .color(TEXT3),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(ui, Icon::Close, 34.0, Some(CARD2), true, None).clicked()
                                && !busy
                            {
                                self.proof = None;
                                self.proof_preview = None;
                            }
                        });
                    });
                });
        } else {
            let resp = Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(20)
                .inner_margin(Margin::same(24))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        let (irect, _) =
                            ui.allocate_exact_size(Vec2::splat(46.0), egui::Sense::hover());
                        ui.painter().rect_filled(irect, CornerRadius::same(14), CARD2);
                        ui.painter().rect_stroke(
                            irect,
                            CornerRadius::same(14),
                            Stroke::new(1.0, BORDER),
                            egui::StrokeKind::Inside,
                        );
                        paint_icon(ui.painter(), Icon::Camera, irect, TEXT2);
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("UPLOAD BUKTI")
                                .size(13.0)
                                .strong()
                                .color(TEXT),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new("Screenshot transfer kamu · JPG / PNG — max 5 MB")
                                .size(11.5)
                                .color(TEXT2),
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
        ui.add_space(16.0);

        if self.method.is_some() {
            if btn_pill(
                ui,
                if busy { "MEMPROSES..." } else { "SUKSEK BAYAR" },
                Some(Icon::Check),
                BtnKind::Primary,
                ui.available_width(),
                48.0,
            )
            .clicked()
                && !busy
            {
                self.submit_payment();
            }
        }
    }

    pub(crate) fn page_pending(&mut self, ui: &mut egui::Ui) {
        let Some(o) = self.active_order.clone() else {
            ui.label(RichText::new("Belum ada pesanan aktif.").color(TEXT2));
            ui.add_space(8.0);
            if pill_btn(ui, "KEMBALI KE BERANDA", true).clicked() {
                self.go(Page::Home);
            }
            return;
        };
        let paid = is_paid_status(&o.status);
        let rejected = is_rejected_status(&o.status);
        let w = ui.available_width();
        let (accent, icon) = if paid {
            (SUCCESS, Icon::Check)
        } else if rejected {
            (DANGER, Icon::Close)
        } else {
            (WARNING, Icon::Clock)
        };
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            let (irect, _) = ui.allocate_exact_size(Vec2::splat(76.0), egui::Sense::hover());
            let p = ui.painter();
            p.circle_filled(irect.center(), 38.0, Color32::from_rgba_unmultiplied(165, 165, 165, 22));
            p.circle_stroke(
                irect.center(),
                37.5,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(165, 165, 165, 80)),
            );
            paint_icon(irect_placeholder);
            ui.add_space(12.0);
            ui.label(
                RichText::new(if paid {
                    "PEMBAYARAN BERHASIL!"
                } else if rejected {
                    "PESANAN DITOLAK"
                } else {
                    "MENUNGGU KONFIRMASI"
                })
                .font(serif(28.0))
                .color(TEXT),
            );
        });
    }
}
