use super::*;

impl App {
    pub(crate) fn page_home(&mut self, ui: &mut egui::Ui) {
        let name = self
            .session
            .as_ref()
            .map(|s| first_word(&s.display_name))
            .unwrap_or_else(|| "Tamu".into());
        ui.add_space(8.0);
        ui.label(
            RichText::new("— KATALOG DIGITAL · HOLOGRAMSTORE")
                .font(mono(9.5))
                .color(ACCENT3),
        );
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(RichText::new("Halo,").size(13.0).color(TEXT2));
            ui.label(RichText::new(format!("{name}.")).size(13.0).strong().color(TEXT));
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Detail visual yang").font(serif(36.0)).color(TEXT));
        ui.label(RichText::new("punya karakter.").font(serif_italic(36.0)).color(ACCENT3));
        ui.add_space(14.0);
        let w = ui.available_width();
        let (line, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), egui::Sense::hover());
        ui.painter().rect_filled(line, CornerRadius::ZERO, BORDER);
        ui.add_space(14.0);
        ui.label(
            RichText::new("Jelajahi pilihan tampilan hologram dan produk digital HoloStore untuk Free Fire.")
                .size(13.0)
                .color(TEXT2),
        );
        ui.add_space(28.0);
        ui.label(RichText::new("PILIH PRODUK KAMU").font(serif(28.0)).color(TEXT));
        ui.label(
            RichText::new("Klik detail atau langsung tambah ke keranjang")
                .size(12.5)
                .color(TEXT2),
        );
        ui.add_space(14.0);

        if self.products_loading {
            ui.label(RichText::new("Memuat produk...").size(13.0).color(TEXT2));
            return;
        }
        if let Some(err) = self.products_err.clone() {
            ui.label(RichText::new(format!("Produk gagal dimuat: {err}")).size(12.5).color(DANGER));
            if pill_btn(ui, "COBA LAGI", true).clicked() {
                self.products_loading = true;
                self.products_err = None;
                self.spawn(|| Msg::Products(api::fetch_products()));
            }
            return;
        }
        if self.products.is_empty() {
            ui.label(RichText::new("BELUM ADA PRODUK").size(13.0).color(TEXT2));
            return;
        }

        let products = self.products.clone();
        let cw = ui.available_width();
        let card_w = ((cw - 12.0) / 2.0).floor();
        let mut i = 0;
        while i < products.len() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for p in products.iter().skip(i).take(2) {
                    let in_wish = self.wishlist.contains(&p.key);
                    Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(20)
                        .inner_margin(Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 16.0);
                            let img = card_w - 16.0;
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(img, img), egui::Sense::hover());
                            let painter = ui.painter().clone();
                            painter.rect_filled(rect, CornerRadius::same(14), Color32::from_rgb(26, 26, 26));
                            painter.rect_stroke(
                                rect,
                                CornerRadius::same(14),
                                Stroke::new(1.0, BORDER),
                                egui::StrokeKind::Inside,
                            );
                            if p.image.is_empty() {
                                painter.text(
                                    rect.center(),
                                    Align2::CENTER_CENTER,
                                    "GAMBAR MENYUSUL",
                                    mono(8.0),
                                    Color32::from_rgb(110, 110, 110),
                                );
                            } else {
                                ui.put(
                                    rect,
                                    egui::Image::new(p.image.as_str())
                                        .fit_to_exact_size(Vec2::splat(img))
                                        .corner_radius(14),
                                );
                            }
                            let hrect = egui::Rect::from_min_size(
                                egui::pos2(rect.right() - 38.0, rect.top() + 8.0),
                                Vec2::splat(30.0),
                            );
                            let hresp = ui.interact(
                                hrect,
                                ui.id().with(("wish", &p.key)),
                                egui::Sense::click(),
                            );
                            let painter = ui.painter().clone();
                            painter.circle_filled(
                                hrect.center(),
                                15.0,
                                Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                            );
                            painter.circle_stroke(
                                hrect.center(),
                                15.0,
                                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
                            );
                            painter.text(
                                hrect.center(),
                                Align2::CENTER_CENTER,
                                if in_wish { "♥" } else { "♡" },
                                FontId::new(15.0, FontFamily::Proportional),
                                if in_wish { DANGER } else { ACCENT3 },
                            );
                            if hresp.clicked() {
                                self.toggle_wishlist(&p.key);
                            }
                            ui.add_space(8.0);
                            ui.label(RichText::new(&p.name).size(12.5).strong().color(TEXT));
                            ui.add_space(1.0);
                            let desc: String = p.description.chars().take(64).collect();
                            ui.label(RichText::new(desc).size(11.0).color(TEXT2));
                            ui.add_space(5.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 18))
                                    .corner_radius(24)
                                    .inner_margin(Margin::symmetric(7, 2))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(&p.tag).font(mono(8.0)).color(TEXT2));
                                    });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("Rp {}", format_rp(p.price)))
                                            .font(sora(12.5))
                                            .color(TEXT),
                                    );
                                });
                            });
                            ui.add_space(7.0);
                            let bw = ((card_w - 16.0) - 6.0) / 2.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if card_btn(ui, "DETAIL", false, bw, 28.0).clicked() {
                                    if p.is_custom {
                                        self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                                    } else {
                                        self.active_product = Some(p.key.clone());
                                        self.go(Page::Product);
                                    }
                                }
                                let cart_label = if p.is_custom { "REQUEST" } else { "+ KERANJANG" };
                                if card_btn(ui, cart_label, true, bw, 28.0).clicked() {
                                    if p.is_custom {
                                        self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                                    } else {
                                        self.add_to_cart(&p.key);
                                    }
                                }
                            });
                        });
                }
            });
            ui.add_space(12.0);
            i += 2;
        }
    }

    pub(crate) fn page_product(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(6.0);
        let Some(key) = self.active_product.clone() else {
            ui.label(RichText::new("Produk tidak ditemukan.").color(TEXT2));
            return;
        };
        let Some(p) = Self::product_by_key(&self.products, &key).cloned() else {
            ui.label(RichText::new("Produk tidak ditemukan.").color(TEXT2));
            return;
        };
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(22)
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(96.0), egui::Sense::hover());
                let painter = ui.painter().clone();
                painter.rect_filled(rect, CornerRadius::same(18), Color32::from_rgb(26, 26, 26));
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(18),
                    Stroke::new(1.0, BORDER),
                    egui::StrokeKind::Inside,
                );
                if p.image.is_empty() {
                    paint_icon(&painter, Icon::Gem, rect.shrink(28.0), ACCENT3);
                } else {
                    ui.put(
                        rect,
                        egui::Image::new(p.image.as_str())
                            .fit_to_exact_size(Vec2::splat(96.0))
                            .corner_radius(18),
                    );
                }
                ui.add_space(12.0);
                ui.label(RichText::new(&p.name).font(serif(32.0)).color(TEXT));
                ui.add_space(2.0);
                Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 18))
                    .corner_radius(24)
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.label(RichText::new(&p.tag).font(mono(8.5)).color(TEXT2));
                    });
                ui.add_space(12.0);
                ui.label(RichText::new(&p.description).size(13.0).color(TEXT2));
                ui.add_space(14.0);
                ui.label(RichText::new("KEUNGGULAN").font(mono(9.5)).color(TEXT3));
                ui.add_space(4.0);
                for f in &p.features {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("✓").size(12.0).color(ACCENT3));
                        ui.label(RichText::new(f).size(12.5).color(TEXT));
                    });
                }
                ui.add_space(14.0);
                Frame::new()
                    .fill(CARD2)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(16)
                    .inner_margin(Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("HARGA").font(mono(9.0)).color(TEXT3));
                        ui.label(
                            RichText::new(format!("Rp {}", format_rp(p.price)))
                                .font(sora(24.0))
                                .color(TEXT),
                        );
                    });
                ui.add_space(14.0);
                let bw = (ui.available_width() - 8.0) / 2.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if ui
                        .add_sized(
                            [bw, 44.0],
                            egui::Button::new(RichText::new("KERANJANG").font(mono(10.5)).color(ACCENT3))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::new(1.0, BORDER2))
                                .corner_radius(24),
                        )
                        .clicked()
                    {
                        self.add_to_cart(&p.key);
                    }
                    if ui
                        .add_sized(
                            [bw, 44.0],
                            egui::Button::new(RichText::new("ORDER NOW").font(mono(10.5)).color(INK))
                                .fill(Color32::from_rgb(242, 242, 242))
                                .corner_radius(24),
                        )
                        .clicked()
                    {
                        self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                    }
                });
            });
    }

    pub(crate) fn page_cart(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← LANJUT BELANJA").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("KERANJANG").font(serif(28.0)).color(TEXT));
        ui.label(RichText::new("Produk yang siap kamu checkout").size(12.5).color(TEXT2));
        ui.add_space(12.0);
        if self.cart.is_empty() {
            empty_box(ui, "🛒", "KERANJANG KOSONG");
            return;
        }
        let cart = self.cart.clone();
        let mut changed = false;
        for item in &cart {
            let Some(p) = Self::product_by_key(&self.products, &item.key).cloned() else {
                continue;
            };
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(16)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&p.name).size(13.5).strong().color(TEXT));
                    ui.label(
                        RichText::new(format!("Rp {} × {}", format_rp(p.price), item.qty))
                            .size(12.0)
                            .color(TEXT2),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.small_button("−").clicked() {
                            if let Some(c) = self.cart.iter_mut().find(|c| c.key == item.key) {
                                if c.qty > 1 {
                                    c.qty -= 1;
                                } else {
                                    self.cart.retain(|c| c.key != item.key);
                                }
                                changed = true;
                            }
                        }
                        ui.label(RichText::new(format!("{}", item.qty)).size(13.0).color(TEXT));
                        if ui.small_button("+").clicked() {
                            if let Some(c) = self.cart.iter_mut().find(|c| c.key == item.key) {
                                c.qty = (c.qty + 1).min(99);
                            }
                            changed = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Hapus").size(11.5).color(DANGER))
                                        .frame(false),
                                )
                                .clicked()
                            {
                                self.cart.retain(|c| c.key != item.key);
                                changed = true;
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }
        if changed {
            self.save_state();
        }
        let cart_now = self.cart.clone();
        let total = self.subtotal(&cart_now);
        let total_items: u32 = cart_now.iter().map(|c| c.qty).sum();
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(16)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Total Item").size(12.5).color(TEXT2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{total_items} item")).size(12.5).color(TEXT));
                    });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Total Bayar").size(12.5).color(TEXT2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Rp {}", format_rp(total)))
                                .size(14.0)
                                .strong()
                                .color(TEXT),
                        );
                    });
                });
                ui.add_space(10.0);
                if pill_btn(ui, "✓ CHECKOUT", true).clicked() {
                    let items = self.cart.clone();
                    self.start_checkout(items);
                }
            });
    }
}
