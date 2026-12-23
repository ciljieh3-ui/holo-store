use super::logic::{is_paid_status, is_rejected_status};
use super::*;

impl App {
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
        let now_t = ui.ctx().input(|i| i.time) as f32;
        let page_t = ui
            .ctx()
            .data(|d| d.get_temp::<Instant>(egui::Id::new("page_at")))
            .map(|t| (t.elapsed().as_secs_f32() / 0.55).clamp(0.0, 1.0))
            .unwrap_or(1.0);
        let pop = 0.70 + 0.30 * back_out(page_t);
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            let (irect, _) = ui.allocate_exact_size(Vec2::splat(76.0), egui::Sense::hover());
            let p = ui.painter();
            let c = irect.center();
            if !paid && !rejected {
                // Two slow sonar rings while the order waits for confirmation.
                for k in 0..2 {
                    let ph = (now_t * 0.75 + k as f32 * 0.5).fract();
                    let rr = 38.0 + ph * 24.0;
                    let ra = (1.0 - ph) * (1.0 - ph) * 85.0;
                    p.circle_stroke(
                        c,
                        rr,
                        Stroke::new(1.3, Color32::from_rgba_unmultiplied(245, 158, 11, ra as u8)),
                    );
                }
            }
            if paid {
                p.circle_stroke(
                    c,
                    43.0 + (now_t * 2.2).sin() * 1.5,
                    Stroke::new(1.2, Color32::from_rgba_unmultiplied(126, 231, 135, 46)),
                );
            }
            p.circle_filled(c, 38.0, Color32::from_rgba_unmultiplied(165, 165, 165, 22));
            p.circle_stroke(
                c,
                37.5,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(165, 165, 165, 80)),
            );
            let icon_rect = egui::Rect::from_center_size(c, Vec2::splat(76.0 * pop));
            paint_icon(p, icon, icon_rect, accent);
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
            ui.add_space(4.0);
            ui.label(
                RichText::new(if paid {
                    "Terima kasih! Pesanan sedang diproses admin."
                } else if rejected {
                    "Admin menolak pesanan ini. Hubungi admin untuk info lanjut."
                } else {
                    "Pesanan + bukti sudah dikirim ke admin."
                })
                .size(13.0)
                .color(TEXT2),
            );
            ui.add_space(14.0);
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(16)
                .inner_margin(Margin::symmetric(22, 12))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("KODE ORDER")
                            .font(mono(8.5))
                            .color(TEXT3),
                    );
                    ui.add_space(2.0);
                    ui.label(RichText::new(&o.order_number).font(mono(16.0)).color(TEXT));
                });
            ui.add_space(12.0);
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(165, 165, 165, 22))
                .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(165, 165, 165, 62)))
                .corner_radius(24)
                .inner_margin(Margin::symmetric(14, 7))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(if paid {
                            "Pembayaran terkonfirmasi"
                        } else if rejected {
                            "Pesanan ditolak"
                        } else {
                            "Menunggu konfirmasi..."
                        })
                        .size(11.5)
                        .strong()
                        .color(ACCENT3),
                    );
                });
        });
        ui.add_space(14.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(18)
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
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
            ui.add_space(12.0);
            Frame::new()
                .fill(CARD2)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(18)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("BENEFIT BEBAS REQUEST TERBUKA")
                            .font(mono(9.5))
                            .color(TEXT3),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Pilih warna hologram dan kirim foto referensi ke admin.")
                            .size(12.0)
                            .color(TEXT2),
                    );
                    ui.add_space(10.0);
                    if btn_pill(
                        ui,
                        "REQUEST WARNA",
                        Some(Icon::Sparkle),
                        BtnKind::Primary,
                        ui.available_width(),
                        44.0,
                    )
                    .clicked()
                    {
                        self.add_paid_bebas(&o.order_number, &o.items_text, o.total);
                        self.go(Page::Warna);
                    }
                    ui.add_space(8.0);
                    if btn_pill(
                        ui,
                        "FORMULIR BEBAS",
                        Some(Icon::Upload),
                        BtnKind::Outline,
                        ui.available_width(),
                        44.0,
                    )
                    .clicked()
                    {
                        self.add_paid_bebas(&o.order_number, &o.items_text, o.total);
                        self.go(Page::Bebas);
                    }
                });
        }

        ui.add_space(14.0);
        let tg_url = format!("https://t.me/{}", ADMIN_TG.trim_start_matches('@'));
        if link_btn(ui, "CHAT ADMIN DI TELEGRAM", Some(Icon::Send)).clicked() {
            platform::open_url(&tg_url);
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let bw = (w - 8.0) / 2.0;
            if btn_pill(ui, "CEK STATUS", Some(Icon::Refresh), BtnKind::Outline, bw, 44.0).clicked() {
                self.refresh_order_status();
                self.toast("Memeriksa status...");
            }
            if btn_pill(ui, "BERANDA", Some(Icon::Home), BtnKind::Primary, bw, 44.0).clicked() {
                self.go(Page::Home);
            }
        });
    }

    pub(crate) fn page_music(&mut self, ui: &mut egui::Ui) {
        if back_btn(ui, "← KEMBALI").clicked() {
            self.go(Page::Home);
        }
        ui.add_space(8.0);
        page_header(
            ui,
            Some(Icon::Music),
            "Music",
            "Cari lagu, putar audio, ikuti lirik tersinkron",
        );
        let w = ui.available_width();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let iw = (w - 84.0).max(120.0);
            ui.allocate_ui_with_layout(
                Vec2::new(iw, 42.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    text_input(ui, &mut self.music_query, "Cari musik...", false);
                },
            );
            let busy = self.music_busy;
            if btn_pill(
                ui,
                if busy { "..." } else { "CARI" },
                Some(Icon::Search),
                BtnKind::Primary,
                76.0,
                42.0,
            )
            .clicked()
                && !busy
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
            ui.add_space(4.0);
            ui.label(RichText::new(&self.music_err).size(12.0).color(DANGER));
        }
        ui.add_space(12.0);

        // ── Now playing card ──
        if let Some(cur) = self.music_current.clone() {
            let yt_url = format!("https://www.youtube.com/watch?v={}", cur.id);
            Frame::new()
                .fill(CARD2)
                .stroke(Stroke::new(1.0, BORDER2))
                .corner_radius(20)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let now_t = ui.ctx().input(|i| i.time) as f32;
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("SEDANG DIPUTAR")
                                .font(mono(9.0))
                                .color(TEXT3),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            equalizer(
                                ui,
                                30.0,
                                14.0,
                                now_t,
                                self.music_state == MusicState::Playing,
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(&cur.title).font(sora(14.0)).color(TEXT));
                    ui.label(RichText::new(&cur.channel).size(11.5).color(TEXT3));
                    ui.add_space(6.0);
                    let status_text = match self.music_state {
                        MusicState::Loading => "Memuat audio...".to_string(),
                        MusicState::Playing => "Memutar".to_string(),
                        MusicState::Paused => "Dijeda".to_string(),
                        MusicState::Error => "Gagal memutar".to_string(),
                        MusicState::Idle => String::new(),
                    };
                    if !status_text.is_empty() {
                        ui.label(
                            RichText::new(status_text).size(11.0).color(
                                if self.music_state == MusicState::Error {
                                    DANGER
                                } else {
                                    SUCCESS
                                },
                            ),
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
                            ui.label(
                                RichText::new(fmt_music_time(self.music_pos))
                                    .font(mono(10.0))
                                    .color(TEXT3),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(fmt_music_time(self.music_dur))
                                        .font(mono(10.0))
                                        .color(TEXT3),
                                );
                            });
                        });
                    } else if self.music_state == MusicState::Loading {
                        ui.label(RichText::new("Menyiapkan audio...").size(11.0).color(TEXT3));
                    }
                    ui.add_space(10.0);
                    let avail = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        ui.add_space(((avail - 150.0) / 2.0).max(0.0));
                        if icon_button(ui, Icon::Prev, 44.0, Some(CARD), true, None).clicked() {
                            self.music_step(-1);
                        }
                        let center = match self.music_state {
                            MusicState::Playing => Icon::Pause,
                            _ => Icon::Play,
                        };
                        if primary_icon_button(ui, center, 52.0).clicked() {
                            self.music_toggle();
                        }
                        if icon_button(ui, Icon::Next, 44.0, Some(CARD), true, None).clicked() {
                            self.music_step(1);
                        }
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let bw = (ui.available_width() - 8.0) / 2.0;
                        let lyr_label = if self.music_lyrics_open { "TUTUP LIRIK" } else { "LIRIK" };
                        if btn_pill(ui, lyr_label, None, BtnKind::Outline, bw, 40.0).clicked() {
                            self.music_lyrics_open = !self.music_lyrics_open;
                        }
                        if btn_pill(ui, "BUKA DI YOUTUBE", None, BtnKind::Outline, bw, 40.0)
                            .clicked()
                        {
                            platform::open_url(&yt_url);
                        }
                    });
                });

            if self.music_lyrics_open {
                ui.add_space(10.0);
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(20)
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("LIRIK").font(mono(9.5)).color(TEXT3));
                            if self.music_lyrics_plain {
                                ui.label(RichText::new("PLAIN").font(mono(8.5)).color(TEXT3));
                            } else if !self.music_lyrics.is_empty() {
                                ui.label(RichText::new("SYNC").font(mono(8.5)).color(SUCCESS));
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
                                                .corner_radius(14)
                                                .inner_margin(Margin::symmetric(12, 9))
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
                                            ui.add_space(3.0);
                                            ui.label(
                                                RichText::new(&l.text)
                                                    .size(12.5)
                                                    .color(if past { TEXT3 } else { TEXT2 }),
                                            );
                                            ui.add_space(3.0);
                                        }
                                    }
                                });
                            if need_scroll {
                                self.music_scroll_idx = active;
                            }
                        } else if self.music_lyrics_status.is_empty() {
                            ui.label(RichText::new("Memuat lirik...").size(11.5).color(TEXT3));
                        }
                    });
            }
            ui.add_space(16.0);
            ui.label(RichText::new("HASIL PENCARIAN").font(mono(9.5)).color(TEXT3));
            ui.add_space(6.0);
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
                .stroke(Stroke::new(
                    1.0,
                    if is_cur {
                        Color32::from_rgba_unmultiplied(165, 165, 165, 115)
                    } else {
                        BORDER
                    },
                ))
                .corner_radius(16)
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if !r.thumbnail.is_empty() {
                            ui.add(
                                egui::Image::new(r.thumbnail.as_str())
                                    .fit_to_exact_size(Vec2::new(52.0, 36.0))
                                    .corner_radius(8),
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
            let resp = resp.interact(egui::Sense::click());
            let hov = ui.ctx().animate_bool_with_time_and_easing(
                resp.id.with("music_hov"),
                resp.hovered(),
                0.18,
                egui::emath::easing::cubic_out,
            );
            paint_hover_ring(ui, resp.rect, 16, hov);
            if resp.clicked() {
                self.music_play(r);
            }
            ui.add_space(7.0);
        }
    }
}
