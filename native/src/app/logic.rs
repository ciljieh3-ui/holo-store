use super::*;

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, data_dir: PathBuf) -> Self {
        let ctx = cc.egui_ctx.clone();
        setup_fonts(&ctx);
        setup_style(&ctx);
        let _ = std::fs::create_dir_all(&data_dir);
        egui_extras::install_image_loaders(&ctx);

        let saved = load_json::<Saved>(&data_dir.join("state.json")).unwrap_or_default();
        let mut session = load_json::<Session>(&data_dir.join("session.json"));
        if let Some(s) = &session {
            if s.access_token.is_empty() {
                session = None;
            }
        }
        let request_id = if saved.request_id.is_empty() {
            format!("hs-{}-{}", api::now_secs(), rand_part())
        } else {
            saved.request_id.clone()
        };

        let (tx, rx) = channel();
        let app = Self {
            ctx,
            tx,
            rx,
            data_dir,
            page: Page::Home,
            drawer: false,
            products: Vec::new(),
            products_loading: true,
            products_err: None,
            broadcasts: Vec::new(),
            free_items: Vec::new(),
            free_loading: false,
            session,
            auth_open: false,
            auth_mode: AuthMode::Login,
            auth_name: String::new(),
            auth_email: String::new(),
            auth_password: String::new(),
            auth_msg: String::new(),
            auth_busy: false,
            pending_checkout: false,
            account_open: false,
            account_name: String::new(),
            account_pw: String::new(),
            account_msg: String::new(),
            account_msg_bad: false,
            cart: saved.cart,
            wishlist: saved.wishlist,
            history: saved.history,
            seen_notifs: saved.seen_notifs,
            request_id,
            active_product: None,
            checkout: Vec::new(),
            voucher_input: String::new(),
            voucher_msg: String::new(),
            voucher_msg_bad: false,
            voucher: None,
            method: None,
            buyer_email: String::new(),
            pay_busy: false,
            active_order: None,
            pending_note: String::new(),
            last_poll: Instant::now(),
            search_id: String::new(),
            search_email: String::new(),
            search_busy: false,
            search_result: None,
            search_err: String::new(),
            proof: None,
            proof_preview: None,
            proof_err: String::new(),
            pick_for: None,
            paid_bebas: saved.paid_bebas,
            bebas_order: String::new(),
            bebas_file: None,
            bebas_preview: None,
            bebas_notes: String::new(),
            bebas_msg: String::new(),
            bebas_msg_bad: false,
            bebas_sending: false,
            warna_saved: saved.warna_saved,
            warna_order: String::new(),
            warna_type: "senjata".into(),
            warna_color: "#06b6d4".into(),
            warna_notes: String::new(),
            warna_msg: String::new(),
            warna_msg_bad: false,
            warna_saving: false,
            leader_rows: Vec::new(),
            leader_loading: false,
            leader_err: String::new(),
            leader_loaded: false,
            chat_thread: None,
            chat_msgs: Vec::new(),
            chat_input: String::new(),
            chat_loading: false,
            chat_sending: false,
            chat_err: None,
            chat_last_fetch: None,
            music_query: String::new(),
            music_results: Vec::new(),
            music_busy: false,
            music_err: String::new(),
            music_current: None,
            music_engine: None,
            music_state: MusicState::Idle,
            music_pos: 0.0,
            music_dur: 0.0,
            music_err_play: String::new(),
            music_lyrics: Vec::new(),
            music_lyrics_plain: false,
            music_lyrics_status: String::new(),
            music_lyrics_open: false,
            music_lyric_idx: 0,
            music_scroll_idx: usize::MAX,
            music_loading_id: String::new(),
            toast: None,
        };
        app.spawn(|| Msg::Products(api::fetch_products()));
        app.spawn(|| Msg::Broadcasts(api::fetch_broadcasts()));
        app.spawn(|| Msg::FreeItems(api::fetch_free_items()));
        app
    }

    // ───────────── helpers ─────────────

    pub(crate) fn spawn<F: FnOnce() -> Msg + Send + 'static>(&self, f: F) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let msg = f();
            let _ = tx.send(msg);
            ctx.request_repaint();
        });
    }

    pub(crate) fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub(crate) fn save_session(&self) {
        let path = self.data_dir.join("session.json");
        match &self.session {
            Some(s) => {
                let _ = std::fs::write(path, serde_json::to_string(s).unwrap_or_default());
            }
            None => {
                let _ = std::fs::remove_file(path);
            }
        }
    }

    pub(crate) fn save_state(&self) {
        let saved = Saved {
            cart: self.cart.clone(),
            wishlist: self.wishlist.clone(),
            history: self.history.clone(),
            seen_notifs: self.seen_notifs.clone(),
            request_id: self.request_id.clone(),
            paid_bebas: self.paid_bebas.clone(),
            warna_saved: self.warna_saved.clone(),
        };
        let _ = std::fs::write(
            self.data_dir.join("state.json"),
            serde_json::to_string(&saved).unwrap_or_default(),
        );
    }

    pub(crate) fn display_name(&self) -> String {
        self.session
            .as_ref()
            .map(|s| s.display_name.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Tamu".into())
    }

    pub(crate) fn token(&self) -> Option<String> {
        self.session.as_ref().map(|s| s.access_token.clone())
    }

    pub(crate) fn go(&mut self, page: Page) {
        self.page = page;
        self.drawer = false;
        if page == Page::Notifs {
            let ids: Vec<String> = self.broadcasts.iter().map(|b| b.id.clone()).collect();
            for id in ids {
                if !self.seen_notifs.contains(&id) {
                    self.seen_notifs.push(id);
                }
            }
            self.save_state();
        }
        if page == Page::FreeCenter && self.free_items.is_empty() {
            self.free_loading = true;
            self.spawn(|| Msg::FreeItems(api::fetch_free_items()));
        }
        if page == Page::Chat {
            self.open_chat();
        }
        if page == Page::Testimoni {
            self.load_leaderboard();
        }
        if page == Page::Warna {
            self.init_warna();
        }
        if page == Page::Bebas {
            self.init_bebas();
        }
        if page == Page::Payment {
            self.proof = None;
            self.proof_preview = None;
            self.proof_err.clear();
        }
        if page == Page::Music {
            // keep playing while browsing
        }
    }

    pub(crate) fn open_auth(&mut self, mode: AuthMode) {
        self.auth_mode = mode;
        self.auth_msg.clear();
        self.auth_password.clear();
        if let Some(s) = &self.session {
            self.auth_email = s.email.clone();
            self.auth_name = s.display_name.clone();
        }
        self.auth_open = true;
    }

    pub(crate) fn product_by_key<'a>(products: &'a [Product], key: &str) -> Option<&'a Product> {
        products.iter().find(|p| p.key == key)
    }

    pub(crate) fn cart_count(&self) -> u32 {
        self.cart.iter().map(|c| c.qty).sum()
    }

    pub(crate) fn add_to_cart(&mut self, key: &str) {
        if let Some(item) = self.cart.iter_mut().find(|c| c.key == key) {
            item.qty = (item.qty + 1).min(99);
        } else {
            self.cart.push(CartItem {
                key: key.to_string(),
                qty: 1,
            });
        }
        self.save_state();
        self.toast("Ditambah ke keranjang");
    }

    pub(crate) fn toggle_wishlist(&mut self, key: &str) {
        if let Some(i) = self.wishlist.iter().position(|k| k == key) {
            self.wishlist.remove(i);
            self.toast("Dihapus dari wishlist");
        } else {
            self.wishlist.push(key.to_string());
            self.toast("Ditambah ke wishlist");
        }
        self.save_state();
    }

    pub(crate) fn subtotal(&self, items: &[CartItem]) -> i64 {
        items
            .iter()
            .filter_map(|c| Self::product_by_key(&self.products, &c.key).map(|p| p.price * c.qty as i64))
            .sum()
    }

    pub(crate) fn discount(&self, items: &[CartItem]) -> i64 {
        let Some(v) = &self.voucher else { return 0 };
        let sub = self.subtotal(items);
        let d: i64 = items
            .iter()
            .filter_map(|c| Self::product_by_key(&self.products, &c.key))
            .filter(|p| p.slug == v.product_slug || p.key == v.product_slug)
            .map(|_| {
                items
                    .iter()
                    .find(|c| {
                        Self::product_by_key(&self.products, &c.key)
                            .map(|p| p.slug == v.product_slug || p.key == v.product_slug)
                            .unwrap_or(false)
                    })
                    .map(|c| v.discount_per_unit * c.qty as i64)
                    .unwrap_or(0)
            })
            .sum();
        d.min(sub)
    }

    pub(crate) fn items_text(&self, items: &[CartItem]) -> String {
        items
            .iter()
            .filter_map(|c| {
                Self::product_by_key(&self.products, &c.key)
                    .map(|p| if c.qty > 1 { format!("{} ×{}", p.name, c.qty) } else { p.name.clone() })
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub(crate) fn start_checkout(&mut self, items: Vec<CartItem>) {
        if items.is_empty() {
            self.toast("Keranjang kosong");
            return;
        }
        let Some(s) = &self.session else {
            self.pending_checkout = true;
            self.drawer = false;
            self.open_auth(AuthMode::Login);
            return;
        };
        self.checkout = items;
        self.buyer_email = s.email.clone();
        self.voucher = None;
        self.voucher_input.clear();
        self.voucher_msg.clear();
        self.voucher_msg_bad = false;
        self.method = None;
        self.pay_busy = false;
        self.page = Page::Payment;
        self.drawer = false;
    }

    pub(crate) fn apply_voucher(&mut self) {
        let Some(token) = self.token() else {
            self.open_auth(AuthMode::Login);
            return;
        };
        let code = self.voucher_input.trim().to_uppercase();
        if code.is_empty() {
            self.voucher_msg = "Masukkan kode voucher dulu.".into();
            self.voucher_msg_bad = true;
            return;
        }
        self.voucher_msg = "Memeriksa voucher...".into();
        self.voucher_msg_bad = false;
        let items_keys: Vec<String> = self.checkout.iter().map(|c| c.key.clone()).collect();
        let products = self.products.clone();
        self.spawn(move || {
            let res = api::fetch_vouchers(&token).map(|list| {
                list.into_iter()
                    .filter(|v| v.code.eq_ignore_ascii_case(&code))
                    .filter(|v| {
                        items_keys.iter().any(|k| {
                            products
                                .iter()
                                .find(|p| p.key == *k)
                                .map(|p| p.slug == v.product_slug || p.key == v.product_slug)
                                .unwrap_or(false)
                        })
                    })
                    .collect::<Vec<_>>()
            });
            Msg::Voucher(res)
        });
    }

    pub(crate) fn submit_payment(&mut self) {
        let Some(session) = self.session.clone() else {
            self.open_auth(AuthMode::Login);
            return;
        };
        let Some(method) = self.method else {
            self.toast("Pilih metode pembayaran dulu");
            return;
        };
        if self.pay_busy {
            return;
        }
        let Some(proof) = self.proof.clone() else {
            self.proof_err = "Upload bukti pembayaran dulu.".into();
            self.toast("Upload bukti pembayaran dulu");
            return;
        };
        let email = self.buyer_email.trim().to_string();
        if email.is_empty() || !email.eq_ignore_ascii_case(&session.email) {
            self.toast("Gunakan email akun yang sedang login.");
            return;
        }
        self.pay_busy = true;
        self.proof_err.clear();
        let items: Vec<(String, String, u32)> = self
            .checkout
            .iter()
            .filter_map(|c| {
                Self::product_by_key(&self.products, &c.key)
                    .map(|p| (p.slug.clone(), p.name.clone(), c.qty))
            })
            .collect();
        let has_bebas = self.checkout.iter().any(|c| {
            Self::product_by_key(&self.products, &c.key)
                .map(|p| p.is_custom)
                .unwrap_or(false)
        });
        let voucher_code = self.voucher.as_ref().map(|v| v.code.clone()).unwrap_or_default();
        let name = session.display_name.clone();
        let request_id = self.request_id.clone();
        self.spawn(move || {
            let res = (|| -> Result<(OrderInfo, String), String> {
                let order = api::create_order(
                    &session.access_token,
                    &name,
                    &email,
                    method,
                    &request_id,
                    &voucher_code,
                    &items,
                    has_bebas,
                )?;
                if order.id.is_empty() {
                    return Err("Respons server tidak lengkap".into());
                }
                let ext = match proof.mime.as_str() {
                    "image/png" => "png",
                    "image/webp" => "webp",
                    _ => "jpg",
                };
                let storage_path = format!(
                    "{}/{}/proof-{}.{}",
                    session.user_id,
                    order.id,
                    rand_part(),
                    ext
                );
                api::upload_object(
                    "payment-proofs",
                    &storage_path,
                    &session.access_token,
                    &proof.mime,
                    proof.bytes.clone(),
                )
                .map_err(|e| {
                    format!(
                        "Pesanan {} tersimpan, tetapi upload bukti gagal: {e}",
                        order.order_number
                    )
                })?;
                api::insert_payment_submission(
                    &session.access_token,
                    &order.id,
                    &session.user_id,
                    &storage_path,
                )
                .map_err(|e| {
                    format!(
                        "Bukti tersimpan, tetapi catatan pembayaran gagal: {e}"
                    )
                })?;
                let note = match api::notify_order(&session.access_token, &order.id) {
                    Ok(()) => "Pesanan dan bukti pembayaran berhasil dikirim. Menunggu konfirmasi admin.".to_string(),
                    Err(_) => "Pesanan tersimpan dan bukti pembayaran sudah diunggah. Notifikasi admin belum aktif.".to_string(),
                };
                Ok((order, note))
            })();
            Msg::OrderCreated(res)
        });
    }

    pub(crate) fn open_chat(&mut self) {
        let Some(s) = self.session.clone() else { return };
        if self.chat_loading {
            return;
        }
        self.chat_loading = true;
        self.chat_err = None;
        let name = self.display_name();
        if let Some(tid) = self.chat_thread.clone() {
            self.fetch_chat_messages();
            let _ = (tid, name);
            self.chat_loading = false;
            return;
        }
        self.spawn(move || {
            let res = api::chat_thread(&s.access_token, &s.user_id, &name);
            Msg::ChatInit(res)
        });
    }

    pub(crate) fn fetch_chat_messages(&mut self) {
        let (Some(s), Some(tid)) = (self.session.clone(), self.chat_thread.clone()) else {
            return;
        };
        self.chat_last_fetch = Some(Instant::now());
        self.spawn(move || Msg::ChatMessages(api::chat_messages(&s.access_token, &tid)));
    }

    pub(crate) fn send_chat(&mut self) {
        let Some(s) = self.session.clone() else {
            self.open_auth(AuthMode::Login);
            return;
        };
        let Some(tid) = self.chat_thread.clone() else {
            self.toast("Chat belum siap. Coba lagi.");
            return;
        };
        let body = self.chat_input.trim().to_string();
        if body.is_empty() || self.chat_sending {
            return;
        }
        if body.chars().count() > 3000 {
            self.toast("Pesan maksimal 3.000 karakter");
            return;
        }
        self.chat_input.clear();
        self.chat_sending = true;
        self.chat_err = None;
        self.spawn(move || Msg::ChatSent(api::send_chat(&s.access_token, &tid, &s.user_id, &body)));
    }

    pub(crate) fn refresh_order_status(&mut self) {
        let (Some(s), Some(o)) = (self.session.clone(), self.active_order.clone()) else {
            return;
        };
        if o.id.is_empty() {
            return;
        }
        self.spawn(move || Msg::OrderStatus(api::fetch_order(&s.access_token, &o.id)));
    }

    // ───────────── message pump ─────────────

    pub(crate) fn drain(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Products(res) => {
                    self.products_loading = false;
                    match res {
                        Ok(p) => {
                            self.products = p;
                            self.products_err = None;
                        }
                        Err(e) => self.products_err = Some(e),
                    }
                }
                Msg::Broadcasts(Ok(b)) => self.broadcasts = b,
                Msg::Broadcasts(Err(_)) => {}
                Msg::FreeItems(res) => {
                    self.free_loading = false;
                    if let Ok(f) = res {
                        self.free_items = f;
                    }
                }
                Msg::Login(res) => {
                    self.auth_busy = false;
                    match res {
                        Ok(s) => {
                            self.session = Some(s);
                            self.save_session();
                            self.auth_open = false;
                            self.auth_msg.clear();
                            self.toast("Berhasil masuk");
                            if self.pending_checkout {
                                self.pending_checkout = false;
                                let items = self.cart.clone();
                                self.start_checkout(items);
                            }
                        }
                        Err(e) => self.auth_msg = auth_err_text(&e),
                    }
                }
                Msg::Signup(res) => {
                    self.auth_busy = false;
                    match res {
                        Ok((Some(s), _)) => {
                            self.session = Some(s);
                            self.save_session();
                            self.auth_open = false;
                            self.toast("Akun dibuat dan masuk");
                            if self.pending_checkout {
                                self.pending_checkout = false;
                                let items = self.cart.clone();
                                self.start_checkout(items);
                            }
                        }
                        Ok((None, info)) => {
                            self.auth_msg = info;
                            self.auth_mode = AuthMode::Login;
                        }
                        Err(e) => self.auth_msg = auth_err_text(&e),
                    }
                }
                Msg::ProfileUpdated(res) => match res {
                    Ok(s) => {
                        self.session = Some(s);
                        self.save_session();
                        self.account_msg = "Tersimpan.".into();
                        self.account_msg_bad = false;
                        self.account_pw.clear();
                    }
                    Err(e) => {
                        self.account_msg = auth_err_text(&e);
                        self.account_msg_bad = true;
                    }
                },
                Msg::Voucher(res) => match res {
                    Ok(list) => {
                        if let Some(v) = list.into_iter().next() {
                            self.voucher_msg = format!(
                                "Voucher {} dipakai: potongan Rp {} / item",
                                v.code,
                                api::format_rp(v.discount_per_unit)
                            );
                            self.voucher_msg_bad = false;
                            self.voucher = Some(v);
                        } else {
                            self.voucher = None;
                            self.voucher_msg = "Voucher tidak valid untuk produk ini.".into();
                            self.voucher_msg_bad = true;
                        }
                    }
                    Err(e) => {
                        self.voucher = None;
                        self.voucher_msg = format!("Voucher gagal dicek: {e}");
                        self.voucher_msg_bad = true;
                    }
                },
                Msg::OrderCreated(res) => {
                    self.pay_busy = false;
                    match res {
                        Ok((o, note)) => {
                            let now = api::now_secs();
                            self.history.insert(
                                0,
                                HistoryItem {
                                    id: o.order_number.clone(),
                                    name: o.name.clone(),
                                    email: o.email.clone(),
                                    items_text: o.items_text.clone(),
                                    total: o.total,
                                    method: o.method.clone(),
                                    time: now,
                                },
                            );
                            self.history.truncate(50);
                            self.active_order = Some(o);
                            self.cart.clear();
                            self.request_id = format!("hs-{}-{}", api::now_secs(), rand_part());
                            self.save_state();
                            self.pending_note = note;
                            self.last_poll = Instant::now();
                            self.page = Page::Pending;
                        }
                        Err(e) => {
                            self.pending_note = format!("Pesanan belum berhasil: {e}");
                            self.proof_err = e.clone();
                            self.toast("Checkout belum berhasil");
                        }
                    }
                }
                Msg::OrderStatus(res) => {
                    if let Ok(Some(row)) = res {
                        let paid = is_paid_status(&row.status);
                        if let Some(o) = &mut self.active_order {
                            o.status = row.status.clone();
                        }
                        if !row.admin_note.is_empty() {
                            self.pending_note = format!("Catatan admin: {}", row.admin_note);
                        }
                        if paid {
                            if let Some(o) = self.active_order.clone() {
                                if o.has_bebas {
                                    self.add_paid_bebas(&o.order_number, &o.items_text, o.total);
                                }
                            }
                        }
                    }
                }
                Msg::SearchOrder(res) => {
                    self.search_busy = false;
                    match res {
                        Ok(r) => {
                            self.search_result = r;
                            self.search_err.clear();
                        }
                        Err(e) => {
                            self.search_result = None;
                            self.search_err = e;
                        }
                    }
                }
                Msg::ChatInit(res) => {
                    self.chat_loading = false;
                    match res {
                        Ok(tid) => {
                            self.chat_thread = Some(tid);
                            self.fetch_chat_messages();
                        }
                        Err(e) => self.chat_err = Some(e),
                    }
                }
                Msg::ChatMessages(res) => match res {
                    Ok(msgs) => {
                        self.chat_msgs = msgs;
                        self.chat_err = None;
                        if let (Some(s), Some(tid)) =
                            (self.session.clone(), self.chat_thread.clone())
                        {
                            let tx = self.tx.clone();
                            let t = s.access_token.clone();
                            std::thread::spawn(move || {
                                api::mark_chat_read(&t, &tid);
                                let _ = tx;
                            });
                        }
                    }
                    Err(e) => self.chat_err = Some(e),
                },
                Msg::ChatSent(res) => {
                    self.chat_sending = false;
                    match res {
                        Ok(()) => self.fetch_chat_messages(),
                        Err(e) => self.chat_err = Some(format!("Pesan gagal dikirim: {e}")),
                    }
                }
                Msg::Music(res) => {
                    self.music_busy = false;
                    match res {
                        Ok(list) => {
                            self.music_results = list;
                            self.music_err.clear();
                        }
                        Err(e) => {
                            self.music_results.clear();
                            self.music_err = e;
                        }
                    }
                }
                Msg::BebasSent(res) => {
                    self.bebas_sending = false;
                    match res {
                        Ok(_) => {
                            self.bebas_file = None;
                            self.bebas_preview = None;
                            self.bebas_notes.clear();
                            self.bebas_msg = "Request berhasil dikirim ke admin melalui chat. Pantau balasan di menu Chat.".into();
                            self.bebas_msg_bad = false;
                            self.toast("Request Bebas terkirim");
                        }
                        Err(e) => {
                            self.bebas_msg = format!("Request belum terkirim: {e}. Coba lagi.");
                            self.bebas_msg_bad = true;
                        }
                    }
                }
                Msg::WarnaSaved(res) => {
                    self.warna_saving = false;
                    match res {
                        Ok(sent) => {
                            if let Some(w) = self
                                .warna_saved
                                .iter_mut()
                                .find(|w| w.order_id == self.warna_order)
                            {
                                w.sent = sent;
                            }
                            self.save_state();
                            self.warna_msg = if sent {
                                "Pilihan tersimpan dan diteruskan ke admin. Status: menunggu diproses.".into()
                            } else {
                                "Pilihan tersimpan di perangkat kamu. Admin akan memprosesnya; kirim juga lewat Chat CS bila ingin konfirmasi cepat.".into()
                            };
                            self.warna_msg_bad = false;
                            self.toast("Pilihan warna tersimpan");
                        }
                        Err(e) => {
                            self.warna_msg = format!("Pilihan warna belum tersimpan: {e}");
                            self.warna_msg_bad = true;
                        }
                    }
                }
                Msg::Leaderboard(res) => {
                    self.leader_loading = false;
                    self.leader_loaded = true;
                    match res {
                        Ok(rows) => {
                            self.leader_err.clear();
                            let month = api::current_month_key();
                            let mut agg: Vec<LeaderRow> = Vec::new();
                            for r in rows {
                                if api::month_key_of_iso(&r.created_at) != month {
                                    continue;
                                }
                                let name = if r.buyer_name.trim().is_empty() {
                                    "Pelanggan".to_string()
                                } else {
                                    r.buyer_name.trim().to_string()
                                };
                                if let Some(x) = agg.iter_mut().find(|x| x.name == name) {
                                    x.total += r.total;
                                    x.count += 1;
                                    if r.created_at > x.last {
                                        x.last = r.created_at.clone();
                                    }
                                } else {
                                    agg.push(LeaderRow {
                                        name,
                                        total: r.total,
                                        count: 1,
                                        last: r.created_at.clone(),
                                    });
                                }
                            }
                            agg.sort_by(|a, b| {
                                b.total
                                    .cmp(&a.total)
                                    .then_with(|| b.last.cmp(&a.last))
                            });
                            self.leader_rows = agg;
                        }
                        Err(e) => {
                            self.leader_err = e;
                        }
                    }
                }
                Msg::MusicAudio(res) => {
                    match res {
                        Ok((path, dur)) => {
                            if self
                                .music_current
                                .as_ref()
                                .map(|m| m.id == self.music_loading_id)
                                .unwrap_or(false)
                            {
                                self.music_dur = if dur > 0.0 { dur } else { self.music_dur };
                                match MusicEngine::load_and_play(&path) {
                                    Ok(engine) => {
                                        self.music_engine = Some(engine);
                                        self.music_state = MusicState::Playing;
                                        self.music_pos = 0.0;
                                        self.music_err_play.clear();
                                    }
                                    Err(e) => {
                                        self.music_engine = None;
                                        self.music_state = MusicState::Error;
                                        self.music_err_play = e;
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            if self
                                .music_current
                                .as_ref()
                                .map(|m| m.id == self.music_loading_id)
                                .unwrap_or(false)
                            {
                                self.music_engine = None;
                                self.music_state = MusicState::Error;
                                self.music_err_play = e;
                            }
                        }
                    }
                }
                Msg::Lyrics(res) => {
                    match res {
                        Ok((lines, plain)) => {
                            if !self.music_loading_id.is_empty() {
                                self.music_lyrics = lines;
                                self.music_lyrics_plain = plain;
                                self.music_lyrics_status.clear();
                                self.music_lyric_idx = 0;
                            }
                        }
                        Err(e) => {
                            if !self.music_loading_id.is_empty() {
                                self.music_lyrics.clear();
                                self.music_lyrics_status = e;
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) fn is_paid_status(status: &str) -> bool {
    let st = status.to_lowercase();
    st.contains("paid")
        || st.contains("success")
        || st.contains("approve")
        || st.contains("confirm")
        || st.contains("complete")
        || st.contains("processing")
}

pub(crate) fn is_rejected_status(status: &str) -> bool {
    let st = status.to_lowercase();
    st.contains("reject") || st.contains("cancel") || st.contains("refund")
}


impl App {
    // ───────────── image picker ─────────────

    pub(crate) fn start_pick(&mut self, target: PickTarget) {
        self.pick_for = Some(target);
        self.proof_err.clear();
        platform::pick_image();
    }

    pub(crate) fn poll_picker(&mut self) {
        if self.pick_for.is_none() {
            return;
        }
        let Some(outcome) = platform::take_picked() else {
            return;
        };
        let target = self.pick_for.take();
        match outcome {
            PickOutcome::Picked { path, name } => {
                let res = Self::load_picked(&path, &name);
                let _ = std::fs::remove_file(&path);
                match (target, res) {
                    (Some(t), Ok(file)) => {
                        let preview = self.make_preview(&file.bytes);
                        match t {
                            PickTarget::Proof => {
                                self.proof = Some(file);
                                self.proof_preview = preview;
                                self.proof_err.clear();
                            }
                            PickTarget::Bebas => {
                                self.bebas_file = Some(file);
                                self.bebas_preview = preview;
                                self.bebas_msg.clear();
                                self.bebas_msg_bad = false;
                            }
                        }
                    }
                    (Some(PickTarget::Proof), Err(e)) => self.proof_err = e,
                    (Some(PickTarget::Bebas), Err(e)) => {
                        self.bebas_msg = e;
                        self.bebas_msg_bad = true;
                    }
                    _ => {}
                }
            }
            PickOutcome::Cancelled => {}
            PickOutcome::Error(e) => match target {
                Some(PickTarget::Proof) => self.proof_err = format!("Gagal memilih gambar: {e}"),
                Some(PickTarget::Bebas) => {
                    self.bebas_msg = format!("Gagal memilih gambar: {e}");
                    self.bebas_msg_bad = true;
                }
                None => {}
            },
        }
    }

    fn load_picked(path: &str, name: &str) -> Result<PickedFile, String> {
        let meta = std::fs::metadata(path).map_err(|e| format!("File tidak bisa dibaca: {e}"))?;
        if meta.len() > 5 * 1024 * 1024 {
            return Err("Ukuran gambar maksimal 5 MB.".into());
        }
        let bytes = std::fs::read(path).map_err(|e| format!("File tidak bisa dibaca: {e}"))?;
        let fmt = image::guess_format(&bytes)
            .map_err(|_| "Gunakan gambar JPG, PNG, atau WEBP.".to_string())?;
        let mime = match fmt {
            image::ImageFormat::Jpeg => "image/jpeg",
            image::ImageFormat::Png => "image/png",
            image::ImageFormat::WebP => "image/webp",
            _ => return Err("Gunakan gambar JPG, PNG, atau WEBP.".into()),
        };
        Ok(PickedFile {
            name: name.to_string(),
            size: bytes.len() as u64,
            mime: mime.to_string(),
            bytes,
        })
    }

    fn make_preview(&self, bytes: &[u8]) -> Option<egui::TextureHandle> {
        let img = image::load_from_memory(bytes).ok()?;
        let img = img.thumbnail(640, 640).to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        Some(self.ctx.load_texture(
            format!("picked-{}", api::now_secs()),
            color,
            egui::TextureOptions::LINEAR,
        ))
    }

    // ───────────── paid Bebas Request tracking ─────────────

    pub(crate) fn add_paid_bebas(&mut self, order_id: &str, items_text: &str, total: i64) {
        if order_id.is_empty() {
            return;
        }
        if self.paid_bebas.iter().any(|p| p.order_id == order_id) {
            return;
        }
        self.paid_bebas.insert(
            0,
            PaidBebas {
                order_id: order_id.to_string(),
                items_text: items_text.to_string(),
                total,
            },
        );
        self.paid_bebas.truncate(20);
        self.save_state();
    }

    // ───────────── Top Pembeli ─────────────

    pub(crate) fn load_leaderboard(&mut self) {
        let Some(token) = self.token() else {
            self.leader_rows.clear();
            self.leader_loaded = true;
            self.leader_err.clear();
            return;
        };
        if self.leader_loading {
            return;
        }
        self.leader_loading = true;
        self.leader_err.clear();
        self.spawn(move || Msg::Leaderboard(api::fetch_my_verified_orders(&token)));
    }

    // ───────────── Request Warna / Formulir Bebas ─────────────

    pub(crate) fn init_warna(&mut self) {
        if self.warna_order.is_empty()
            || !self.paid_bebas.iter().any(|p| p.order_id == self.warna_order)
        {
            self.warna_order = self
                .paid_bebas
                .first()
                .map(|p| p.order_id.clone())
                .unwrap_or_default();
        }
        if let Some(saved) = self
            .warna_saved
            .iter()
            .find(|w| w.order_id == self.warna_order)
            .cloned()
        {
            if saved.product_type == "senjata" || saved.product_type == "fullbody" {
                self.warna_type = saved.product_type.clone();
            }
            if !saved.color_hex.is_empty() {
                self.warna_color = saved.color_hex.clone();
            }
            self.warna_notes = saved.notes.clone();
        }
        self.warna_msg.clear();
        self.warna_msg_bad = false;
    }

    pub(crate) fn init_bebas(&mut self) {
        if self.bebas_order.is_empty()
            || !self.paid_bebas.iter().any(|p| p.order_id == self.bebas_order)
        {
            self.bebas_order = self
                .paid_bebas
                .first()
                .map(|p| p.order_id.clone())
                .unwrap_or_default();
        }
        self.bebas_msg.clear();
        self.bebas_msg_bad = false;
    }

    pub(crate) fn submit_bebas(&mut self) {
        let Some(session) = self.session.clone() else {
            self.open_auth(AuthMode::Login);
            return;
        };
        if self.bebas_sending {
            return;
        }
        let Some(file) = self.bebas_file.clone() else {
            self.bebas_msg = "Pilih gambar referensi terlebih dahulu.".into();
            self.bebas_msg_bad = true;
            return;
        };
        self.bebas_sending = true;
        self.bebas_msg = "Mengirim request ke admin...".into();
        self.bebas_msg_bad = false;
        let name = self.display_name();
        let notes = {
            let n = self.bebas_notes.trim();
            if n.is_empty() {
                "Tidak ada catatan tambahan.".to_string()
            } else {
                n.chars().take(500).collect::<String>()
            }
        };
        self.spawn(move || {
            let res = (|| -> Result<bool, String> {
                let thread = match session_thread(&session, &name) {
                    Ok(t) => t,
                    Err(e) => return Err(e),
                };
                let ext = match file.mime.as_str() {
                    "image/png" => "png",
                    "image/webp" => "webp",
                    _ => "jpg",
                };
                let path = format!(
                    "{}/{}/request-{}{}.{}",
                    session.user_id,
                    thread,
                    rand_part(),
                    rand_part(),
                    ext
                );
                api::upload_object(
                    "chat-attachments",
                    &path,
                    &session.access_token,
                    &file.mime,
                    file.bytes.clone(),
                )?;
                let body = format!(
                    "REQUEST BEBAS HOLOSTORE\n\nSaya mengirim gambar referensi untuk request custom.\nCatatan: {notes}"
                );
                api::send_chat_with_image(
                    &session.access_token,
                    &thread,
                    &session.user_id,
                    &body,
                    Some(&path),
                )?;
                Ok(true)
            })();
            Msg::BebasSent(res)
        });
    }

    pub(crate) fn save_warna(&mut self) {
        let Some(session) = self.session.clone() else {
            self.open_auth(AuthMode::Login);
            return;
        };
        if self.warna_saving {
            return;
        }
        if self.warna_order.is_empty() {
            self.warna_msg = "Belum ada pesanan Bebas Request yang lunas.".into();
            self.warna_msg_bad = true;
            return;
        }
        let color = warna_color_info(&self.warna_color);
        let type_label = if self.warna_type == "fullbody" {
            "Holo Full Body"
        } else {
            "Holo Senjata"
        };
        let notes: String = self.warna_notes.trim().chars().take(300).collect();
        let saved = WarnaSaved {
            order_id: self.warna_order.clone(),
            product_type: self.warna_type.clone(),
            color_hex: color.hex.to_string(),
            color_name: color.name.to_string(),
            notes: notes.clone(),
            sent: false,
        };
        if let Some(w) = self
            .warna_saved
            .iter_mut()
            .find(|w| w.order_id == saved.order_id)
        {
            *w = saved.clone();
        } else {
            self.warna_saved.push(saved);
        }
        self.save_state();
        self.warna_saving = true;
        self.warna_msg = "Menyimpan pilihan...".into();
        self.warna_msg_bad = false;
        let order_id = self.warna_order.clone();
        let ptype = self.warna_type.clone();
        let name = self.display_name();
        self.spawn(move || {
            let res = (|| -> Result<bool, String> {
                let mut sent = false;
                if api::upsert_warna_request(
                    &session.access_token,
                    &order_id,
                    &session.user_id,
                    &ptype,
                    color.name,
                    color.hex,
                    &notes,
                )
                .is_ok()
                {
                    sent = true;
                }
                if let Ok(thread) = session_thread(&session, &name) {
                    let body = format!(
                        "REQUEST WARNA HOLOSTORE\n\nOrder: {order_id}\nJenis: {type_label}\nWarna: {} ({}){}\n\nPilihan dikirim dari tab Request Warna.",
                        color.name,
                        color.hex,
                        if notes.is_empty() {
                            String::new()
                        } else {
                            format!("\nCatatan: {notes}")
                        }
                    );
                    if api::send_chat_with_image(
                        &session.access_token,
                        &thread,
                        &session.user_id,
                        &body,
                        None,
                    )
                    .is_ok()
                    {
                        sent = true;
                    }
                }
                Ok(sent)
            })();
            Msg::WarnaSaved(res)
        });
    }

    // ───────────── Music player + synced lyrics (like Square) ─────────────

    pub(crate) fn music_play(&mut self, item: MusicItem) {
        if let Some(old) = self.music_engine.take() {
            old.stop();
        }
        self.music_loading_id = item.id.clone();
        self.music_current = Some(item.clone());
        self.music_state = MusicState::Loading;
        self.music_err_play.clear();
        self.music_pos = 0.0;
        self.music_dur = 0.0;
        self.music_lyric_idx = 0;
        self.music_scroll_idx = usize::MAX;
        self.music_lyrics.clear();
        self.music_lyrics_plain = false;
        self.music_lyrics_status = "Memuat lirik...".into();
        self.music_lyrics_open = true;
        let dir = self.data_dir.join("music");
        let id = item.id.clone();
        let title = item.title.clone();
        let channel = item.channel.clone();
        self.spawn(move || {
            let dest = dir.join(format!("{id}.m4a"));
            let res = api::download_music_audio(&id, &dest)
                .map(|dur| (dest.to_string_lossy().to_string(), dur));
            Msg::MusicAudio(res)
        });
        self.spawn(move || Msg::Lyrics(api::fetch_lyrics(&title, &channel)));
    }

    pub(crate) fn music_toggle(&mut self) {
        match self.music_state {
            MusicState::Playing => {
                if let Some(e) = &self.music_engine {
                    e.pause();
                }
                self.music_state = MusicState::Paused;
            }
            MusicState::Paused => {
                if let Some(e) = &self.music_engine {
                    e.resume();
                }
                self.music_state = MusicState::Playing;
            }
            MusicState::Error | MusicState::Idle => {
                if let Some(cur) = self.music_current.clone() {
                    self.music_play(cur);
                }
            }
            MusicState::Loading => {}
        }
    }

    pub(crate) fn music_seek(&mut self, secs: f64) {
        let secs = secs.clamp(0.0, self.music_dur.max(0.0));
        if let Some(e) = &self.music_engine {
            e.seek(secs);
        }
        self.music_pos = secs;
    }

    pub(crate) fn music_step(&mut self, delta: i32) {
        let Some(cur) = &self.music_current else {
            return;
        };
        let Some(idx) = self.music_results.iter().position(|m| m.id == cur.id) else {
            return;
        };
        let len = self.music_results.len() as i32;
        if len == 0 {
            return;
        }
        let next = (idx as i32 + delta).rem_euclid(len) as usize;
        let item = self.music_results[next].clone();
        self.music_play(item);
    }

    pub(crate) fn tick_music(&mut self) {
        if self.music_state == MusicState::Playing {
            let (pos, finished) = match &self.music_engine {
                Some(e) => (e.position(), e.finished()),
                None => (0.0, false),
            };
            self.music_pos = if self.music_dur > 0.0 {
                pos.min(self.music_dur)
            } else {
                pos
            };
            if finished {
                self.music_step(1);
            }
        }
        if !self.music_lyrics.is_empty() {
            let t = self.music_pos;
            let mut idx = 0usize;
            for (i, l) in self.music_lyrics.iter().enumerate() {
                if l.t <= t {
                    idx = i;
                } else {
                    break;
                }
            }
            self.music_lyric_idx = idx;
        }
    }
}

fn session_thread(session: &Session, name: &str) -> Result<String, String> {
    api::chat_thread(&session.access_token, &session.user_id, name)
}
