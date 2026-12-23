use super::*;

impl App {
    pub(crate) fn page_wishlist(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        page_header(ui, Some(Icon::Heart), "WISHLIST SAYA", "");
        let wish = self.wishlist.clone();
        let items: Vec<Product> = wish
            .iter()
            .filter_map(|k| Self::product_by_key(&self.products, k).cloned())
            .collect();
        if items.is_empty() {
            empty_box(
                ui,
                Icon::Heart,
                "WISHLIST KOSONG",
                "Tekan ikon hati di produk untuk menyimpannya di sini.",
            );
            return;
        }
        let cw = ui.available_width();
        let card_w = ((cw - 12.0) / 2.0).floor();
        let mut i = 0;
        while i < items.len() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                for p in items.iter().skip(i).take(2) {
                    self.product_card(ui, p, card_w);
                }
            });
            ui.add_space(12.0);
            i += 2;
        }
    }

    pub(crate) fn page_testimoni(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Trophy),
            "Top Pembeli",
            "Ringkasan transaksi bulan ini",
        );
        let month = api::current_month_label();
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(24)
            .inner_margin(Margin::symmetric(13, 7))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let (irect, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                    paint_icon(ui.painter(), Icon::Calendar, irect, TEXT2);
                    ui.label(RichText::new(month).size(11.0).color(TEXT2));
                });
            });
        ui.add_space(16.0);

        if self.session.is_none() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(20)
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("Masuk untuk melihat ringkasan transaksi terverifikasi.")
                            .size(12.5)
                            .color(TEXT2),
                    );
                    ui.add_space(10.0);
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
            ui.spacing_mut().item_spacing.x = 9.0;
            let w = (ui.available_width() - 18.0) / 3.0;
            for (label, value) in [
                ("Pembeli", format!("{}", rows.len())),
                ("Transaksi", format!("{t_tr}")),
                ("Total", format!("Rp {}", format_rp(t_pd))),
            ] {
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(18)
                    .inner_margin(Margin::symmetric(8, 14))
                    .show(ui, |ui| {
                        ui.set_width(w - 16.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(value)
                                    .font(serif(20.0))
                                    .color(TEXT),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(label.to_uppercase())
                                    .font(mono(8.5))
                                    .color(TEXT3),
                            );
                        });
                    });
            }
        });
        ui.add_space(16.0);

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
            ui.add_space(8.0);
            if pill_btn(ui, "COBA LAGI", false).clicked() {
                self.leader_loading = false;
                self.load_leaderboard();
            }
            return;
        }
        if rows.is_empty() {
            empty_box(
                ui,
                Icon::Trophy,
                "Belum ada data transaksi",
                "Ringkasan akan muncul setelah transaksi tercatat.",
            );
            return;
        }
        let me = self.display_name();
        for (i, r) in rows.iter().enumerate() {
            let rank = i + 1;
            let gold = rank == 1;
            let is_me = r.name == me;
            let rank_color = match rank {
                1 => Color32::from_rgb(240, 212, 154),
                2 => Color32::from_rgb(214, 222, 230),
                3 => Color32::from_rgb(224, 169, 126),
                _ => TEXT2,
            };
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(
                    1.0,
                    if is_me {
                        Color32::from_rgba_unmultiplied(165, 165, 165, 107)
                    } else {
                        BORDER
                    },
                ))
                .corner_radius(18)
                .inner_margin(Margin::same(13))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        Frame::new()
                            .fill(CARD2)
                            .stroke(Stroke::new(
                                1.0,
                                if rank <= 3 {
                                    Color32::from_rgba_unmultiplied(186, 186, 186, 70)
                                } else {
                                    BORDER
                                },
                            ))
                            .corner_radius(11)
                            .inner_margin(Margin::symmetric(10, 9))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!("#{rank}"))
                                        .font(mono(11.0))
                                        .color(rank_color),
                                );
                            });
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if gold {
                                    let (irect, _) =
                                        ui.allocate_exact_size(Vec2::splat(15.0), egui::Sense::hover());
                                    paint_icon(ui.painter(), Icon::Crown, irect, rank_color);
                                }
                                ui.label(RichText::new(&r.name).font(sora(13.0)).color(TEXT));
                                if is_me {
                                    Frame::new()
                                        .fill(Color32::from_rgb(245, 158, 11))
                                        .corner_radius(4)
                                        .inner_margin(Margin::symmetric(5, 1))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("KAMU")
                                                    .font(mono(8.0))
                                                    .color(INK),
                                            );
                                        });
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
                                ui.label(RichText::new("TOTAL").font(mono(8.0)).color(TEXT3));
                                ui.label(
                                    RichText::new(format!("Rp {}", format_rp(r.total)))
                                        .font(sora(12.5))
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
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Bell),
            "NOTIFIKASI",
            "Semua pengumuman & promo dari admin",
        );
        if self.broadcasts.is_empty() {
            empty_box(
                ui,
                Icon::Bell,
                "BELUM ADA NOTIFIKASI",
                "Pengumuman baru dari admin akan tampil di sini.",
            );
            return;
        }
        let list = self.broadcasts.clone();
        for n in list {
            let mut open: Option<String> = None;
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(18)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let (irect, _) =
                            ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(irect, CornerRadius::same(12), CARD2);
                        p.rect_stroke(
                            irect,
                            CornerRadius::same(12),
                            Stroke::new(1.0, BORDER),
                            egui::StrokeKind::Inside,
                        );
                        paint_icon(p, Icon::Bell, irect, TEXT2);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&n.title)
                                    .font(sora(13.5))
                                    .color(TEXT),
                            );
                            ui.label(
                                RichText::new(short_date(&n.created_at))
                                    .size(11.0)
                                    .color(TEXT3),
                            );
                        });
                    });
                    ui.add_space(10.0);
                    ui.label(RichText::new(&n.message).size(12.5).color(TEXT2));
                    if !n.cta_url.is_empty() {
                        ui.add_space(10.0);
                        let label = if n.cta_label.is_empty() {
                            "BUKA LINK".to_string()
                        } else {
                            n.cta_label.clone()
                        };
                        if link_btn(ui, &label, Some(Icon::Send)).clicked() {
                            open = Some(n.cta_url.clone());
                        }
                    }
                });
            if let Some(u) = open {
                platform::open_url(&u);
            }
            ui.add_space(9.0);
        }
    }

    pub(crate) fn page_free(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new("KONTEN PILIHAN ADMIN")
                .font(mono(9.5))
                .color(ACCENT3),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(RichText::new("PUSAT ").font(serif(32.0)).color(TEXT));
            ui.label(RichText::new("FREE").font(serif(32.0)).color(ACCENT3));
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new("Kumpulan item, link, dan bonus gratis dari admin")
                .size(13.0)
                .color(TEXT2),
        );
        ui.add_space(20.0);
        if self.free_loading {
            ui.label(RichText::new("Memuat...").size(12.5).color(TEXT2));
            return;
        }
        if self.free_items.is_empty() {
            empty_box(
                ui,
                Icon::Gift,
                "BELUM ADA ITEM GRATIS",
                "Item gratis dari admin akan muncul di sini.",
            );
            return;
        }
        let list = self.free_items.clone();
        for it in list {
            let mut open: Option<String> = None;
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(22)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if !it.image_url.is_empty() {
                        ui.add(
                            egui::Image::new(it.image_url.as_str())
                                .fit_to_exact_size(Vec2::new(ui.available_width(), 140.0))
                                .corner_radius(14),
                        );
                        ui.add_space(8.0);
                    }
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        let (irect, _) =
                            ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                        paint_icon(ui.painter(), Icon::Sparkle, irect, ACCENT3);
                        ui.label(
                            RichText::new("GRATIS")
                                .font(mono(8.5))
                                .color(ACCENT3),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(short_date(&it.created_at))
                                    .size(10.5)
                                    .color(TEXT3),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(&it.title).font(sora(14.0)).color(TEXT));
                    ui.add_space(10.0);
                    if it.link_url.starts_with("https://") || it.link_url.starts_with("http://") {
                        if link_btn(ui, "AMBIL SEKARANG", Some(Icon::Send)).clicked() {
                            open = Some(it.link_url.clone());
                        }
                    } else {
                        ui.label(RichText::new("LINK TIDAK TERSEDIA").size(11.0).color(TEXT3));
                    }
                });
            if let Some(u) = open {
                platform::open_url(&u);
            }
            ui.add_space(12.0);
        }
    }

    pub(crate) fn page_bebas(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Upload),
            "FORMULIR BEBAS REQUEST",
            "Kirim foto referensi untuk request custom ke admin",
        );

        if self.paid_bebas.is_empty() {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(22)
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(
                            "Formulir ini terbuka setelah pembelian Bebas Request dikonfirmasi admin.",
                        )
                        .size(12.5)
                        .color(TEXT2),
                    );
                    ui.add_space(12.0);
                    if pill_btn(ui, "CEK PESANAN", true).clicked() {
                        self.go(Page::CekOrder);
                    }
                    ui.add_space(8.0);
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
            .corner_radius(22)
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("BEBAS REQUEST").font(sora(16.0)).color(TEXT));

                if paid.len() > 1 {
                    form_label(ui, "PESANAN");
                    for p in &paid {
                        let active = p.order_id == sel.order_id;
                        let label = format!(
                            "{} — {}",
                            p.order_id,
                            if p.items_text.is_empty() { "Bebas Request" } else { &p.items_text }
                        );
                        if btn_pill(
                            ui,
                            &label,
                            Some(if active { Icon::Check } else { Icon::List }),
                            if active { BtnKind::Soft } else { BtnKind::Outline },
                            ui.available_width(),
                            40.0,
                        )
                        .clicked()
                        {
                            self.bebas_order = p.order_id.clone();
                        }
                        ui.add_space(5.0);
                    }
                }

                ui.add_space(8.0);
                Frame::new()
                    .fill(CARD2)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(16)
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        row(ui, "Kode Order", &sel.order_id);
                        row(ui, "Status", "Pembayaran lunas");
                    });

                ui.add_space(14.0);
                for b in [
                    "Bebas request desain",
                    "Bebas request warna",
                    "Konsultasi langsung dengan admin",
                ] {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 9.0;
                        let (irect, _) =
                            ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                        ui.painter().circle_filled(
                            irect.center(),
                            9.0,
                            Color32::from_rgba_unmultiplied(165, 165, 165, 36),
                        );
                        paint_icon(ui.painter(), Icon::Check, irect, ACCENT3);
                        ui.label(RichText::new(b).size(12.5).color(TEXT));
                    });
                    ui.add_space(4.0);
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Pemilihan jenis hologram dan warna sekarang ada di tab Request Warna — benefit khusus pembeli Bebas Request yang sudah lunas.")
                        .size(12.0)
                        .color(TEXT2),
                );
                ui.add_space(10.0);
                if btn_pill(
                    ui,
                    "BUKA REQUEST WARNA →",
                    Some(Icon::Sparkle),
                    BtnKind::Outline,
                    ui.available_width(),
                    44.0,
                )
                .clicked()
                {
                    self.go(Page::Warna);
                }

                ui.add_space(16.0);
                form_label(ui, "FOTO REFERENSI");
                let busy = self.bebas_sending;
                if let Some(file) = self.bebas_file.clone() {
                    Frame::new()
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER2))
                        .corner_radius(18)
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if let Some(tex) = self.bebas_preview.clone() {
                                preview_image(ui, &tex, ui.available_width(), 180.0);
                                ui.add_space(8.0);
                            }
                            ui.horizontal(|ui| {
                                if let Some(tex) = self.bebas_preview.clone() {
                                    ui.add(
                                        egui::Image::new((tex.id(), Vec2::splat(48.0)))
                                            .corner_radius(9),
                                    );
                                }
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&file.name).size(12.0).strong().color(TEXT));
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · {}",
                                            format_file_size(file.size),
                                            file.mime
                                        ))
                                        .size(11.0)
                                        .color(TEXT3),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if icon_button(ui, Icon::Close, 34.0, Some(CARD), true, None)
                                        .clicked()
                                        && !busy
                                    {
                                        self.bebas_file = None;
                                        self.bebas_preview = None;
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
                                    RichText::new("PILIH GAMBAR REFERENSI")
                                        .size(13.0)
                                        .strong()
                                        .color(TEXT),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new("Ambil dari galeri · JPG, PNG, WEBP · Maks 5 MB")
                                        .size(11.5)
                                        .color(TEXT2),
                                );
                            });
                        })
                        .response;
                    if resp.interact(egui::Sense::click()).clicked() && !busy {
                        self.start_pick(PickTarget::Bebas);
                    }
                }

                ui.add_space(14.0);
                form_label(ui, "CATATAN");
                ui.add(
                    egui::TextEdit::multiline(&mut self.bebas_notes)
                        .hint_text("Contoh: warna biru neon...")
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .char_limit(500)
                        .font(FontId::new(12.5, FontFamily::Proportional))
                        .text_color(TEXT)
                        .margin(Margin::symmetric(12, 10)),
                );

                ui.add_space(14.0);
                if btn_pill(
                    ui,
                    if busy { "MENGIRIM..." } else { "KIRIM KE ADMIN" },
                    Some(Icon::Send),
                    BtnKind::Primary,
                    ui.available_width(),
                    46.0,
                )
                .clicked()
                    && !busy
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
        ui.add_space(8.0);
        if self.session.is_none() {
            page_header(
                ui,
                Some(Icon::Chat),
                "Customer Service",
                "Masuk dulu untuk chat dengan admin.",
            );
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(20)
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("Masuk dulu untuk chat dengan admin.")
                            .size(12.5)
                            .color(TEXT2),
                    );
                    ui.add_space(10.0);
                    if pill_btn(ui, "MASUK", true).clicked() {
                        self.open_auth(AuthMode::Login);
                    }
                });
            return;
        }

        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(22)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // ── Chat header ──
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let (irect, _) = ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.circle_filled(irect.center(), 20.0, Color32::from_rgba_unmultiplied(165, 165, 165, 24));
                    p.circle_stroke(
                        irect.center(),
                        19.5,
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(165, 165, 165, 72)),
                    );
                    paint_icon(p, Icon::Chat, irect, ACCENT3);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(RichText::new("Customer Service").size(14.0).strong().color(TEXT));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let (drect, _) =
                                ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                            ui.painter().circle_filled(drect.center(), 3.5, SUCCESS);
                            ui.label(RichText::new("Agen online 24 jam").size(11.0).color(TEXT2));
                        });
                    });
                });
                ui.add_space(10.0);
                let (line, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, BORDER);
                ui.add_space(12.0);

                if self.chat_loading && self.chat_msgs.is_empty() {
                    ui.label(RichText::new("Menghubungkan chat...").size(12.5).color(TEXT2));
                }
                if let Some(err) = self.chat_err.clone() {
                    ui.label(
                        RichText::new(format!("Chat bermasalah: {err}"))
                            .size(12.0)
                            .color(DANGER),
                    );
                }
                let msgs = self.chat_msgs.clone();
                if msgs.is_empty() && !self.chat_loading {
                    Frame::new()
                        .fill(CARD2)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(18)
                        .inner_margin(Margin::symmetric(16, 24))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                let (irect, _) =
                                    ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
                                paint_icon(ui.painter(), Icon::Chat, irect, TEXT3);
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("Halo! Ada yang bisa dibantu?")
                                        .font(serif(21.0))
                                        .color(TEXT),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("Tanyakan detail produk atau sampaikan kebutuhan pesananmu.")
                                        .size(12.0)
                                        .color(TEXT2),
                                );
                            });
                        });
                    ui.add_space(8.0);
                }
                for m in &msgs {
                    let admin = m.sender == "admin";
                    ui.horizontal(|ui| {
                        if admin {
                            Frame::new()
                                .fill(CARD2)
                                .stroke(Stroke::new(1.0, BORDER))
                                .corner_radius(16)
                                .inner_margin(Margin::symmetric(13, 9))
                                .show(ui, |ui| {
                                    ui.set_max_width(ui.available_width() * 0.82);
                                    ui.label(RichText::new(&m.body).size(13.0).color(TEXT));
                                    if m.image_path.is_some() {
                                        ui.label(RichText::new("Foto").size(10.5).color(TEXT3));
                                    }
                                });
                        } else {
                            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                                Frame::new()
                                    .fill(TEXT)
                                    .corner_radius(16)
                                    .inner_margin(Margin::symmetric(13, 9))
                                    .show(ui, |ui| {
                                        ui.set_max_width(ui.available_width() * 0.82);
                                        ui.label(RichText::new(&m.body).size(13.0).color(INK));
                                        if m.image_path.is_some() {
                                            ui.label(RichText::new("Foto").size(10.5).color(TEXT3));
                                        }
                                    });
                            });
                        }
                    });
                    ui.add_space(8.0);
                }
                ui.add_space(6.0);
                let (line, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(line, CornerRadius::ZERO, BORDER);
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let w = (ui.available_width() - 50.0).max(120.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(w, 42.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            text_input(ui, &mut self.chat_input, "Ketik pesan...", false);
                        },
                    );
                    if primary_icon_button(ui, Icon::Send, 42.0).clicked() && !self.chat_sending {
                        self.send_chat();
                    }
                });
                ui.add_space(6.0);
            });
        ui.add_space(8.0);
        ui.label(
            RichText::new("Kirim foto di chat belum tersedia di app native. Gunakan website atau Telegram admin.")
                .size(10.5)
                .color(TEXT3),
        );
    }
}
