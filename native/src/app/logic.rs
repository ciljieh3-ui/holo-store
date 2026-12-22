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
        if page == Page::Wishlist || page == Page::Home {
            // nothing else to load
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
        self.pay_busy = true;
        let items: Vec<(String, String, u32)> = self
            .checkout
            .iter()
            .filter_map(|c| {
                Self::product_by_key(&self.products, &c.key)
                    .map(|p| (p.slug.clone(), p.name.clone(), c.qty))
            })
            .collect();
        let voucher_code = self.voucher.as_ref().map(|v| v.code.clone()).unwrap_or_default();
        let name = session.display_name.clone();
        let email = self.buyer_email.clone();
        let request_id = self.request_id.clone();
        self.spawn(move || {
            let res = api::create_order(
                &session.access_token,
                &name,
                &email,
                method,
                &request_id,
                &voucher_code,
                &items,
            );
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
                        Ok(o) => {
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
                            self.pending_note = format!(
                                "Pesanan dibuat. Transfer Rp {} lalu kirim bukti ke admin Telegram {}.",
                                self.active_order
                                    .as_ref()
                                    .map(|o| api::format_rp(o.total))
                                    .unwrap_or_default(),
                                ADMIN_TG
                            );
                            self.last_poll = Instant::now();
                            self.page = Page::Pending;
                        }
                        Err(e) => {
                            self.pending_note = format!("Pesanan belum berhasil: {e}");
                            self.toast("Checkout belum berhasil");
                        }
                    }
                }
                Msg::OrderStatus(res) => {
                    if let Ok(Some(row)) = res {
                        if let Some(o) = &mut self.active_order {
                            o.status = row.status.clone();
                        }
                        if !row.admin_note.is_empty() {
                            self.pending_note = format!("Catatan admin: {}", row.admin_note);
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
            }
        }
    }
}
