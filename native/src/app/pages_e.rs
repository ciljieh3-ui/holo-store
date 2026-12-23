use super::*;

impl App {
    pub(crate) fn page_warna(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Sparkle),
            "Request Warna",
            "Benefit pembeli Bebas Request yang sudah lunas",
        );

        if self.paid_bebas.is_empty() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(22)
                .inner_margin(Margin::same(24))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        let (irect, _) = ui.allocate_exact_size(Vec2::splat(62.0), egui::Sense::hover());
                        ui.painter().rect_filled(irect, CornerRadius::same(18), CARD2);
                        ui.painter().rect_stroke(
                            irect,
                            CornerRadius::same(18),
                            Stroke::new(1.0, BORDER2),
                            egui::StrokeKind::Inside,
                        );
                        paint_icon(ui.painter(), Icon::Lock, irect, TEXT2);
                        ui.add_space(14.0);
                        ui.label(
                            RichText::new("Request Warna masih terkunci")
                                .font(sora(18.0))
                                .color(TEXT),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Request Warna adalah benefit pembelian Bebas Request. Setelah kamu membeli Bebas Request dan pembayarannya dikonfirmasi admin, tab ini terbuka otomatis.",
                            )
                            .size(12.5)
                            .color(TEXT2),
                        );
                    });
                    ui.add_space(14.0);
                    if pill_btn(ui, "LIHAT BEBAS REQUEST", true).clicked() {
                        if let Some(p) = self.products.iter().find(|p| p.is_custom).cloned() {
                            self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                        } else {
                            self.toast("Produk Bebas Request belum termuat");
                        }
                    }
                    ui.add_space(8.0);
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
            .corner_radius(22)
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Request Warna").font(sora(18.0)).color(TEXT));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(165, 165, 165, 28))
                            .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(165, 165, 165, 70)))
                            .corner_radius(24)
                            .inner_margin(Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("Pembayaran lunas")
                                        .size(10.0)
                                        .strong()
                                        .color(ACCENT3),
                                );
                            });
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Pilih jenis hologram dan warna yang kamu inginkan. Pilihan tersimpan untuk pesanan {} dan langsung diteruskan ke admin.",
                        self.warna_order
                    ))
                    .size(12.5)
                    .color(TEXT2),
                );

                if paid.len() > 1 {
                    form_label(ui, "PESANAN BEBAS REQUEST");
                    for p in &paid {
                        let sel = p.order_id == self.warna_order;
                        let label = format!(
                            "{} — {}",
                            p.order_id,
                            if p.items_text.is_empty() { "Bebas Request" } else { &p.items_text }
                        );
                        if btn_pill(
                            ui,
                            &label,
                            Some(if sel { Icon::Check } else { Icon::List }),
                            if sel { BtnKind::Soft } else { BtnKind::Outline },
                            ui.available_width(),
                            40.0,
                        )
                        .clicked()
                        {
                            self.warna_order = p.order_id.clone();
                            self.init_warna();
                        }
                        ui.add_space(5.0);
                    }
                }

                form_label(ui, "JENIS HOLOGRAM");
                Frame::new()
                    .fill(CARD2)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(14)
                    .inner_margin(Margin::same(5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let bw = (ui.available_width() - 6.0) / 2.0;
                            for (val, label) in [("senjata", "Holo Senjata"), ("fullbody", "Holo Full Body")] {
                                let sel = self.warna_type == val;
                                if btn_pill(
                                    ui,
                                    label,
                                    None,
                                    if sel { BtnKind::Primary } else { BtnKind::Outline },
                                    bw,
                                    40.0,
                                )
                                .clicked()
                                {
                                    self.warna_type = val.to_string();
                                }
                            }
                        });
                    });

                form_label(ui, &format!("BEST SELLER UNTUK {}", type_label.to_uppercase()));
                let best = warna_best(&self.warna_type);
                let bw = (ui.available_width() - 8.0) / 2.0;
                let mut idx = 0;
                while idx < best.len() {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for (i, (hex, why)) in best.iter().enumerate().skip(idx).take(2) {
                            let info = warna_color_info(hex);
                            let sel = self.warna_color.eq_ignore_ascii_case(hex);
                            let resp = Frame::new()
                                .fill(if sel { CARD2 } else { CARD })
                                .stroke(Stroke::new(
                                    1.0,
                                    if sel { TEXT } else { BORDER },
                                ))
                                .corner_radius(16)
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width(bw - 20.0);
                                    let (srect, _) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 44.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(
                                        srect,
                                        CornerRadius::same(10),
                                        hex_color(hex),
                                    );
                                    ui.painter().rect_stroke(
                                        srect,
                                        CornerRadius::same(10),
                                        Stroke::new(1.0, BORDER2),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.add_space(8.0);
                                    if i == 0 {
                                        Frame::new()
                                            .fill(TEXT)
                                            .corner_radius(4)
                                            .inner_margin(Margin::symmetric(5, 2))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new("BEST SELLER")
                                                        .font(mono(7.5))
                                                        .color(INK),
                                                );
                                            });
                                        ui.add_space(4.0);
                                    }
                                    ui.label(
                                        RichText::new(info.name)
                                            .font(sora(12.0))
                                            .color(TEXT),
                                    );
                                    ui.add_space(2.0);
                                    ui.label(RichText::new(*why).size(10.0).color(TEXT3));
                                })
                                .response;
                            if resp.interact(egui::Sense::click()).clicked() {
                                self.warna_color = info.hex.to_string();
                            }
                        }
                    });
                    ui.add_space(8.0);
                    idx += 2;
                }

                form_label(ui, "SEMUA WARNA");
                let cw = (ui.available_width() - 16.0) / 3.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for col in WARNA_COLORS {
                        let sel = self.warna_color.eq_ignore_ascii_case(col.hex);
                        let resp = Frame::new()
                            .fill(if sel { CARD2 } else { CARD })
                            .stroke(Stroke::new(
                                1.0,
                                if sel { ACCENT3 } else { BORDER },
                            ))
                            .corner_radius(14)
                            .inner_margin(Margin::symmetric(6, 10))
                            .show(ui, |ui| {
                                ui.set_width(cw - 12.0);
                                ui.vertical_centered(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(
                                        Vec2::splat(32.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(
                                        rect.center(),
                                        16.0,
                                        hex_color(col.hex),
                                    );
                                    ui.painter().circle_stroke(
                                        rect.center(),
                                        15.0,
                                        Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
                                    );
                                    ui.add_space(5.0);
                                    ui.label(
                                        RichText::new(col.name)
                                            .size(10.5)
                                            .strong()
                                            .color(if sel { TEXT } else { TEXT2 }),
                                    );
                                });
                            })
                            .response;
                        if resp.interact(egui::Sense::click()).clicked() {
                            self.warna_color = col.hex.to_string();
                        }
                    }
                });

                form_label(ui, "CATATAN (OPSIONAL)");
                ui.add(
                    egui::TextEdit::multiline(&mut self.warna_notes)
                        .hint_text("Contoh: warna utama cyan, aksen putih di ujung laras.")
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .char_limit(300)
                        .font(FontId::new(12.5, FontFamily::Proportional))
                        .text_color(TEXT)
                        .margin(Margin::symmetric(12, 10)),
                );

                ui.add_space(12.0);
                Frame::new()
                    .fill(CARD2)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(16)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(38.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                rect.center(),
                                19.0,
                                hex_color(cur.hex),
                            );
                            ui.painter().circle_stroke(
                                rect.center(),
                                18.0,
                                Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!("{} · {}", type_label, cur.name))
                                        .font(sora(13.0))
                                        .color(TEXT),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} — pilihan tersimpan setelah tekan Simpan.",
                                        cur.hex
                                    ))
                                    .size(11.0)
                                    .color(TEXT3),
                                );
                            });
                        });
                    });

                ui.add_space(14.0);
                let busy = self.warna_saving;
                if btn_pill(
                    ui,
                    if busy { "MENYIMPAN..." } else { "SIMPAN PILIHAN WARNA" },
                    Some(Icon::Check),
                    BtnKind::Primary,
                    ui.available_width(),
                    46.0,
                )
                .clicked()
                    && !busy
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
                ui.add_space(10.0);
                if let Some(saved) = self
                    .warna_saved
                    .iter()
                    .find(|w| w.order_id == self.warna_order)
                    .cloned()
                {
                    Frame::new()
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER2))
                        .corner_radius(16)
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("PILIHAN TERSIMPAN")
                                    .font(mono(9.0))
                                    .color(TEXT3),
                            );
                            ui.add_space(4.0);
                            ui.label(RichText::new("Pilihan tersimpan").font(sora(13.0)).color(TEXT));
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
                                .size(11.5)
                                .color(TEXT2),
                            );
                            if !saved.notes.is_empty() {
                                ui.label(
                                    RichText::new(format!("Catatan: {}", saved.notes))
                                        .size(11.0)
                                        .color(TEXT3),
                                );
                            }
                        });
                    ui.add_space(10.0);
                }
                if btn_pill(
                    ui,
                    "UPLOAD FOTO REFERENSI →",
                    Some(Icon::Upload),
                    BtnKind::Outline,
                    ui.available_width(),
                    44.0,
                )
                .clicked()
                {
                    self.go(Page::Bebas);
                }
            });
    }
}
