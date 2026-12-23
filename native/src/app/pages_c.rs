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
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ringkasan transaksi bulan ini").size(12.0).color(TEXT3));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                Frame::new()
                    .fill(CARD2)
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("📅 {}", api::current_month_label()))
                                .size(10.5)
                                .color(TEXT2),
                        );
                    });
            });
        });
        ui.add_space(8.0);

        if self.session.is_none() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(14)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("Masuk untuk melihat ringkasan transaksi terverifikasi.")
                            .size(12.5)
                            .color(TEXT2),
                    );
                    ui.add_space(8.0);
                    if pill_btn(ui, "MASUK", true).clicked() {
                        self.open_auth(AuthMode::Login);
                    }
                });
            return;
        }

        let rows = self.leader_rows.clone();
        let t_tr: u32 = rows.iter().map(|r| r.count).sum();
        let t_pd: i64 = rows.iter().map(|r| r.total).sum();
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 12.0) / 3.0;
            for (label, value) in [
                ("Pembeli", format!("{}", rows.len())),
                ("Transaksi", format!("{t_tr}")),
                ("Total", format!("Rp {}", format_rp(t_pd))),
            ] {
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(12)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(w - 20.0);
                        ui.label(RichText::new(label.to_uppercase()).size(9.0).color(TEXT3));
                        ui.label(RichText::new(value).font(sora(13.0)).color(TEXT));
                    });
            }
        });
        ui.add_space(10.0);

        if self.leader_loading {
            ui.label(RichText::new("Memuat ringkasan...").size(12.5).color(TEXT2));
            return;
        }
        if !self.leader_err.is_empty() {
            ui.label(
                RichText::new(format!("Gagal memuat ringkasan: {}", self.leader_err))
                    .size(12.0)
                    .color(DANGER),
            );
            ui.add_space(6.0);
            if pill_btn(ui, "COBA LAGI", false).clicked() {
                self.leader_loading = false;
                self.load_leaderboard();
            }
            return;
        }
        if rows.is_empty() {
            empty_box(ui, "🏆", "Belum ada data transaksi");
            ui.add_space(4.0);
            ui.label(
                RichText::new("Ringkasan akan muncul setelah transaksi tercatat.")
                    .size(11.5)
                    .color(TEXT3),
            );
            return;
        }
        let me = self.display_name();
        for (i, r) in rows.iter().enumerate() {
            let rank = i + 1;
            let gold = rank == 1;
            Frame::new()
                .fill(if gold { CARD2 } else { CARD })
                .stroke(Stroke::new(1.0, if rank <= 3 { TEXT2 } else { BORDER }))
                .corner_radius(12)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        Frame::new()
                            .fill(if rank <= 3 { TEXT } else { CARD2 })
                            .corner_radius(10)
                            .inner_margin(Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!("#{rank}"))
                                        .font(sora(12.0))
                                        .color(if rank <= 3 { INK } else { TEXT2 }),
                                );
                            });
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                if gold {
                                    ui.label(RichText::new("👑").size(12.0));
                                }
                                ui.label(RichText::new(&r.name).font(sora(12.5)).color(TEXT));
                                if r.name == me {
                                    ui.label(
                                        RichText::new("KAMU")
                                            .size(8.5)
                                            .color(INK)
                                            .strong()
                                            .background_color(WARNING),
                                    );
                                }
                            });
                            ui.label(
                                RichText::new(format!(
                                    "{}x transaksi · {}",
                                    r.count,
                                    api::time_ago_iso(&r.last)
                                ))
                                .size(10.5)
                                .color(TEXT3),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new("TOTAL").size(8.5).color(TEXT3));
                                ui.label(
                                    RichText::new(format!("Rp {}", format_rp(r.total)))
                                        .font(sora(12.0))
                                        .color(TEXT),
                                );
                            });
                        });
                    });
                });
            ui.add_space(8.0);
        }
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
            let mut open: Option<String> = None;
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
                        ui.add_space(6.0);
                        let label = if n.cta_label.is_empty() {
                            "BUKA LINK".to_string()
                        } else {
                            n.cta_label.clone()
                        };
                        if link_btn(ui, &label).clicked() {
                            open = Some(n.cta_url.clone());
                        }
                    }
                });
            if let Some(u) = open {
                platform::open_url(&u);
            }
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
            let mut open: Option<String> = None;
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(14)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if !it.image_url.is_empty() {
                        ui.add(
                            egui::Image::new(it.image_url.as_str())
                                .fit_to_exact_size(Vec2::new(ui.available_width().min(260.0), 120.0))
                                .corner_radius(10),
                        );
                        ui.add_space(6.0);
                    }
                    ui.label(RichText::new(format!("✦ GRATIS · {}", it.title)).font(sora(13.0)).color(TEXT));
                    ui.label(RichText::new(short_date(&it.created_at)).size(11.0).color(TEXT3));
                    ui.add_space(6.0);
                    if it.link_url.starts_with("https://") || it.link_url.starts_with("http://") {
                        if link_btn(ui, "AMBIL SEKARANG").clicked() {
                            open = Some(it.link_url.clone());
                        }
                    } else {
                        ui.label(RichText::new("LINK TIDAK TERSEDIA").size(11.0).color(TEXT3));
                    }
                });
            if let Some(u) = open {
                platform::open_url(&u);
            }
            ui.add_space(8.0);
        }
    }

    pub(crate) fn page_bebas(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(4.0);
        ui.label(RichText::new("🎁 FORMULIR BEBAS REQUEST").font(sora(17.0)).color(TEXT));
        ui.label(
            RichText::new("Kirim foto referensi untuk request custom ke admin")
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
                    ui.label(
                        RichText::new("Formulir ini terbuka setelah pembelian Bebas Request dikonfirmasi admin.")
                            .size(12.5)
                            .color(TEXT2),
                    );
                    ui.add_space(10.0);
                    if pill_btn(ui, "CEK PESANAN", true).clicked() {
                        self.go(Page::CekOrder);
                    }
                    ui.add_space(6.0);
                    if pill_btn(ui, "LIHAT PRODUK", false).clicked() {
                        self.go(Page::Home);
                    }
                });
            return;
        }

        let paid = self.paid_bebas.clone();
        let sel = paid
            .iter()
            .find(|p| p.order_id == self.bebas_order)
            .cloned()
            .unwrap_or_else(|| paid[0].clone());

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(16)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("BEBAS REQUEST").font(sora(15.0)).color(TEXT));

                if paid.len() > 1 {
                    ui.add_space(6.0);
                    ui.label(RichText::new("PESANAN").size(10.5).color(TEXT2));
                    for p in &paid {
                        let active = p.order_id == sel.order_id;
                        let label = format!(
                            "{} — {}",
                            p.order_id,
                            if p.items_text.is_empty() { "Bebas Request" } else { &p.items_text }
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(if active { format!("◉ {label}") } else { format!("○ {label}") })
                                        .size(11.0)
                                        .color(if active { TEXT } else { TEXT2 }),
                                )
                                .fill(if active { CARD2 } else { CARD })
                                .stroke(Stroke::new(1.0, if active { TEXT } else { BORDER }))
                                .corner_radius(9)
                                .min_size(Vec2::new(ui.available_width(), 34.0)),
                            )
                            .clicked()
                        {
                            self.bebas_order = p.order_id.clone();
                        }
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(8.0);
                Frame::new()
                    .fill(CARD2)
                    .corner_radius(12)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        row(ui, "Kode Order", &sel.order_id);
                        row(ui, "Status", "Pembayaran lunas");
                    });

                ui.add_space(10.0);
                for b in [
                    "Bebas request desain",
                    "Bebas request warna",
                    "Konsultasi langsung dengan admin",
                ] {
                    ui.label(RichText::new(format!("✓  {b}")).size(12.0).color(TEXT));
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Pemilihan jenis hologram dan warna sekarang ada di tab Request Warna — benefit khusus pembeli Bebas Request yang sudah lunas.")
                        .size(11.5)
                        .color(TEXT2),
                );
                ui.add_space(8.0);
                if pill_btn(ui, "BUKA REQUEST WARNA →", false).clicked() {
                    self.go(Page::Warna);
                }

                ui.add_space(12.0);
                ui.label(RichText::new("FOTO REFERENSI").size(10.5).color(TEXT2));
                let busy = self.bebas_sending;
                if let Some(file) = self.bebas_file.clone() {
                    Frame::new()
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER2))
                        .corner_radius(12)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if let Some(tex) = self.bebas_preview.clone() {
                                preview_image(ui, &tex, ui.available_width(), 180.0);
                            }
                            ui.label(RichText::new(&file.name).size(12.0).color(TEXT));
                            ui.label(
                                RichText::new(format!("{} · {}", format_file_size(file.size), file.mime))
                                    .size(11.0)
                                    .color(TEXT3),
                            );
                            ui.add_space(4.0);
                            if ui
                                .add_enabled(
                                    !busy,
                                    egui::Button::new(RichText::new("HAPUS FOTO").size(11.0).color(DANGER))
                                        .fill(CARD)
                                        .stroke(Stroke::new(1.0, BORDER2))
                                        .corner_radius(8),
                                )
                                .clicked()
                            {
                                self.bebas_file = None;
                                self.bebas_preview = None;
                            }
                        });
                } else {
                    let resp = Frame::new()
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER2))
                        .corner_radius(12)
                        .inner_margin(Margin::same(18))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("📷").size(24.0).color(TEXT2));
                                ui.label(
                                    RichText::new("PILIH GAMBAR REFERENSI")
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
                        self.start_pick(PickTarget::Bebas);
                    }
                }

                ui.add_space(10.0);
                ui.label(RichText::new("CATATAN").size(10.5).color(TEXT2));
                ui.add(
                    egui::TextEdit::multiline(&mut self.bebas_notes)
                        .hint_text("Contoh: warna biru neon...")
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .char_limit(500)
                        .font(FontId::new(12.5, FontFamily::Proportional))
                        .text_color(TEXT)
                        .margin(Margin::symmetric(10, 9)),
                );

                ui.add_space(10.0);
                if ui
                    .add_enabled(
                        !busy,
                        egui::Button::new(
                            RichText::new(if busy { "MENGIRIM..." } else { "KIRIM KE ADMIN" })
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
                    self.submit_bebas();
                }
                if !self.bebas_msg.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&self.bebas_msg)
                            .size(11.5)
                            .color(if self.bebas_msg_bad { DANGER } else { SUCCESS }),
                    );
                }
            });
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
            RichText::new("Kirim foto di chat belum tersedia di app native. Gunakan website atau Telegram admin.")
                .size(10.5)
                .color(TEXT3),
        );
    }
}
