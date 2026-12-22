use super::*;

impl App {
    pub(crate) fn page_home(&mut self, ui: &mut egui::Ui) {
        let name = self
            .session
            .as_ref()
            .map(|s| first_word(&s.display_name))
            .unwrap_or_else(|| "Tamu".into());
        ui.label(
            RichText::new("KATALOG DIGITAL · HOLOGRAMSTORE")
                .size(10.0)
                .color(TEXT3),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("Halo, {name}."))
                .size(13.0)
                .color(TEXT2),
        );
        ui.label(
            RichText::new("Detail visual yang punya karakter.")
                .font(sora(27.0))
                .color(TEXT),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("Jelajahi pilihan tampilan hologram dan produk digital HoloStore untuk Free Fire.")
                .size(12.5)
                .color(TEXT2),
        );
        ui.add_space(16.0);
        ui.label(
            RichText::new("PILIH PRODUK KAMU")
                .font(sora(16.0))
                .color(TEXT),
        );
        ui.label(
            RichText::new("Klik detail atau langsung tambah ke keranjang")
                .size(12.0)
                .color(TEXT3),
        );
        ui.add_space(10.0);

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
        let card_w = ((cw - 10.0) / 2.0).floor();
        let mut i = 0;
        while i < products.len() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for p in products.iter().skip(i).take(2) {
                    let in_wish = self.wishlist.contains(&p.key);
                    Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(16)
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 20.0);
                            ui.set_min_height(190.0);
                            ui.horizontal(|ui| {
                                Frame::new()
                                    .fill(CARD2)
                                    .stroke(Stroke::new(1.0, BORDER))
                                    .corner_radius(12)
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        if p.image.is_empty() {
                                            ui.label(RichText::new("◆").size(22.0).color(TEXT));
                                        } else {
                                            ui.add(
                                                egui::Image::new(p.image.as_str())
                                                    .fit_to_exact_size(Vec2::new(40.0, 40.0)),
                                            );
                                        }
                                    });
                                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                    let h = if in_wish { "♥" } else { "♡" };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(h)
                                                    .size(16.0)
                                                    .color(if in_wish { DANGER } else { TEXT2 }),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        self.toggle_wishlist(&p.key);
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            ui.label(RichText::new(&p.name).font(sora(13.5)).color(TEXT));
                            ui.label(
                                RichText::new(format!("{} · {}", p.tag, format_rp(p.price)))
                                    .size(11.5)
                                    .color(TEXT2),
                            );
                            ui.add_space(4.0);
                            let desc: String = p.description.chars().take(60).collect();
                            ui.label(RichText::new(desc).size(11.0).color(TEXT3));
                            ui.add_space(6.0);
                            let bw = ((card_w - 20.0) - 6.0) / 2.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if ui
                                    .add_sized(
                                        [bw, 30.0],
                                        egui::Button::new(RichText::new("DETAIL").size(10.5).color(TEXT))
                                            .fill(CARD2)
                                            .stroke(Stroke::new(1.0, BORDER2))
                                            .corner_radius(9),
                                    )
                                    .clicked()
                                {
                                    if p.is_custom {
                                        self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                                    } else {
                                        self.active_product = Some(p.key.clone());
                                        self.go(Page::Product);
                                    }
                                }
                                let cart_label = if p.is_custom { "REQUEST" } else { "+ CART" };
                                if ui
                                    .add_sized(
                                        [bw, 30.0],
                                        egui::Button::new(RichText::new(cart_label).size(10.5).color(INK).strong())
                                            .fill(TEXT)
                                            .corner_radius(9),
                                    )
                                    .clicked()
                                {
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
            .corner_radius(18)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                Frame::new()
                    .fill(CARD2)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(16)
                    .inner_margin(Margin::same(18))
                    .show(ui, |ui| {
                        if p.image.is_empty() {
                            ui.label(RichText::new("◆").size(34.0).color(TEXT));
                        } else {
                            ui.add(
                                egui::Image::new(p.image.as_str())
                                    .fit_to_exact_size(Vec2::new(90.0, 90.0)),
                            );
                        }
                    });
                ui.add_space(8.0);
                ui.label(RichText::new(&p.name).font(sora(20.0)).color(TEXT));
                ui.label(RichText::new(&p.tag).size(11.5).color(TEXT2));
                ui.add_space(8.0);
                ui.label(RichText::new(&p.description).size(13.0).color(TEXT2));
                ui.add_space(10.0);
                ui.label(RichText::new("⚡ KEUNGGULAN").size(11.0).color(TEXT2));
                for f in &p.features {
                    ui.label(RichText::new(format!("✓  {f}")).size(12.5).color(TEXT));
                }
                ui.add_space(10.0);
                Frame::new()
                    .fill(CARD2)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(14)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new("HARGA").size(10.0).color(TEXT3));
                        ui.label(
                            RichText::new(format!("Rp {}", format_rp(p.price)))
                                .font(sora(22.0))
                                .color(TEXT),
                        );
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let bw = (ui.available_width() - 8.0) / 2.0;
                    if ui
                        .add_sized(
                            [bw, 42.0],
                            egui::Button::new(RichText::new("🛒 KERANJANG").size(12.5).color(TEXT))
                                .fill(CARD2)
                                .stroke(Stroke::new(1.0, BORDER2))
                                .corner_radius(12),
                        )
                        .clicked()
                    {
                        self.add_to_cart(&p.key);
                    }
                    if ui
                        .add_sized(
                            [bw, 42.0],
                            egui::Button::new(RichText::new("⚡ ORDER NOW").size(12.5).color(INK).strong())
                                .fill(TEXT)
                                .corner_radius(12),
                        )
                        .clicked()
                    {
                        if p.is_custom {
                            self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                        } else {
                            self.start_checkout(vec![CartItem { key: p.key.clone(), qty: 1 }]);
                        }
                    }
                });
            });
    }

    pub(crate) fn page_cart(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← LANJUT BELANJA").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("🛒 KERANJANG").font(sora(18.0)).color(TEXT));
        ui.label(RichText::new("Produk yang siap kamu checkout").size(12.0).color(TEXT3));
        ui.add_space(10.0);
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
                .corner_radius(14)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&p.name).font(sora(13.5)).color(TEXT));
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
            .corner_radius(14)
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
