//! HoloStore native UI (egui). All screens are drawn by Rust; no WebView.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Layout, Margin,
    RichText, ScrollArea, Stroke, Vec2,
};
use serde::{Deserialize, Serialize};

use crate::api::{
    self, format_rp, Broadcast, ChatMsg, FreeItem, LyricLine, MusicItem, OrderInfo, OrderRow,
    Product, Session, Voucher,
};
use crate::audio::MusicEngine;
use crate::platform::{self, PickOutcome};

use widgets::*;
use motion::*;
use icons::*;

// Palette from the live website (web theme layer).
const BG: Color32 = Color32::from_rgb(6, 9, 8);
const BG2: Color32 = Color32::from_rgb(11, 12, 12);
const CARD: Color32 = Color32::from_rgb(14, 14, 14);
const CARD2: Color32 = Color32::from_rgb(19, 19, 19);
const SURFACE: Color32 = Color32::from_rgb(26, 27, 26);
const BORDER: Color32 = Color32::from_rgb(30, 32, 31);
const BORDER2: Color32 = Color32::from_rgb(46, 48, 47);
const TEXT: Color32 = Color32::from_rgb(242, 242, 242);
const TEXT2: Color32 = Color32::from_rgb(173, 173, 173);
const TEXT3: Color32 = Color32::from_rgb(133, 133, 133);
const ACCENT3: Color32 = Color32::from_rgb(208, 208, 208);
const INK: Color32 = Color32::from_rgb(10, 10, 10);
const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
const SUCCESS: Color32 = Color32::from_rgb(126, 231, 135);
const WARNING: Color32 = Color32::from_rgb(245, 158, 11);

const ADMIN_TG: &str = "@ciljiehxit";
const PAY_NUMBER: &str = "083863514876";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Product,
    Cart,
    Wishlist,
    Testimoni,
    Notifs,
    FreeCenter,
    Chat,
    CekOrder,
    History,
    Referral,
    Payment,
    Pending,
    Music,
    Warna,
    Bebas,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickTarget {
    Proof,
    Bebas,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MusicState {
    Idle,
    Loading,
    Playing,
    Paused,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AuthMode {
    Login,
    Signup,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct CartItem {
    key: String,
    qty: u32,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct HistoryItem {
    id: String,
    name: String,
    email: String,
    items_text: String,
    total: i64,
    method: String,
    time: i64,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct PickedFile {
    name: String,
    size: u64,
    mime: String,
    bytes: Vec<u8>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct PaidBebas {
    order_id: String,
    items_text: String,
    total: i64,
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct WarnaSaved {
    order_id: String,
    product_type: String,
    color_hex: String,
    color_name: String,
    notes: String,
    sent: bool,
}

#[derive(Clone, Default)]
struct LeaderRow {
    name: String,
    total: i64,
    count: u32,
    last: String,
}

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    cart: Vec<CartItem>,
    wishlist: Vec<String>,
    history: Vec<HistoryItem>,
    seen_notifs: Vec<String>,
    request_id: String,
    #[serde(default)]
    paid_bebas: Vec<PaidBebas>,
    #[serde(default)]
    warna_saved: Vec<WarnaSaved>,
}

enum Msg {
    Products(Result<Vec<Product>, String>),
    Broadcasts(Result<Vec<Broadcast>, String>),
    FreeItems(Result<Vec<FreeItem>, String>),
    Login(Result<Session, String>),
    Signup(Result<(Option<Session>, String), String>),
    ProfileUpdated(Result<Session, String>),
    Voucher(Result<Vec<Voucher>, String>),
    OrderCreated(Result<(OrderInfo, String), String>),
    OrderStatus(Result<Option<OrderRow>, String>),
    SearchOrder(Result<Option<OrderRow>, String>),
    ChatInit(Result<String, String>),
    ChatMessages(Result<Vec<ChatMsg>, String>),
    ChatSent(Result<(), String>),
    Music(Result<Vec<MusicItem>, String>),
    BebasSent(Result<bool, String>),
    WarnaSaved(Result<bool, String>),
    Leaderboard(Result<Vec<OrderRow>, String>),
    MusicAudio(Result<(String, f64), String>),
    Lyrics(Result<(Vec<LyricLine>, bool), String>),
}

pub struct App {
    ctx: egui::Context,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    data_dir: PathBuf,

    page: Page,
    drawer: bool,

    products: Vec<Product>,
    products_loading: bool,
    products_err: Option<String>,
    broadcasts: Vec<Broadcast>,
    free_items: Vec<FreeItem>,
    free_loading: bool,

    session: Option<Session>,
    auth_open: bool,
    auth_mode: AuthMode,
    auth_name: String,
    auth_email: String,
    auth_password: String,
    auth_msg: String,
    auth_busy: bool,
    pending_checkout: bool,

    account_open: bool,
    account_name: String,
    account_pw: String,
    account_msg: String,
    account_msg_bad: bool,

    cart: Vec<CartItem>,
    wishlist: Vec<String>,
    history: Vec<HistoryItem>,
    seen_notifs: Vec<String>,
    request_id: String,

    active_product: Option<String>,

    checkout: Vec<CartItem>,
    voucher_input: String,
    voucher_msg: String,
    voucher_msg_bad: bool,
    voucher: Option<Voucher>,
    method: Option<&'static str>,
    buyer_email: String,
    pay_busy: bool,

    active_order: Option<OrderInfo>,
    pending_note: String,
    last_poll: Instant,

    search_id: String,
    search_email: String,
    search_busy: bool,
    search_result: Option<OrderRow>,
    search_err: String,

    // Payment proof upload
    proof: Option<PickedFile>,
    proof_preview: Option<egui::TextureHandle>,
    proof_err: String,
    pick_for: Option<PickTarget>,

    // Bebas Request form (paid buyers)
    paid_bebas: Vec<PaidBebas>,
    bebas_order: String,
    bebas_file: Option<PickedFile>,
    bebas_preview: Option<egui::TextureHandle>,
    bebas_notes: String,
    bebas_msg: String,
    bebas_msg_bad: bool,
    bebas_sending: bool,

    // Request Warna form
    warna_saved: Vec<WarnaSaved>,
    warna_order: String,
    warna_type: String,
    warna_color: String,
    warna_notes: String,
    warna_msg: String,
    warna_msg_bad: bool,
    warna_saving: bool,

    // Top Pembeli
    leader_rows: Vec<LeaderRow>,
    leader_loading: bool,
    leader_err: String,
    leader_loaded: bool,

    chat_thread: Option<String>,
    chat_msgs: Vec<ChatMsg>,
    chat_input: String,
    chat_loading: bool,
    chat_sending: bool,
    chat_err: Option<String>,
    chat_last_fetch: Option<Instant>,

    music_query: String,
    music_results: Vec<MusicItem>,
    music_busy: bool,
    music_err: String,
    music_current: Option<MusicItem>,
    music_engine: Option<MusicEngine>,
    music_state: MusicState,
    music_pos: f64,
    music_dur: f64,
    music_err_play: String,
    music_lyrics: Vec<LyricLine>,
    music_lyrics_plain: bool,
    music_lyrics_status: String,
    music_lyrics_open: bool,
    music_lyric_idx: usize,
    music_scroll_idx: usize,
    music_loading_id: String,

    toast: Option<(String, Instant)>,
}

// ───────────── eframe App ─────────────

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();
        self.poll_picker();
        self.tick_music();

        // Poll the active order while the pending page is open.
        if self.page == Page::Pending && self.last_poll.elapsed() > Duration::from_secs(5) {
            self.last_poll = Instant::now();
            self.refresh_order_status();
        }
        // Poll chat while the chat page is open.
        if self.page == Page::Chat && self.session.is_some() && self.chat_thread.is_some() {
            if self.chat_last_fetch.map(|t| t.elapsed() > Duration::from_secs(3)).unwrap_or(true) {
                self.fetch_chat_messages();
            }
            ctx.request_repaint_after(Duration::from_millis(600));
        }
        if self.toast.is_some()
            || self.auth_busy
            || self.pay_busy
            || self.chat_sending
            || self.bebas_sending
            || self.warna_saving
            || self.pick_for.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if self.page == Page::Music && self.music_state != MusicState::Idle {
            ctx.request_repaint_after(Duration::from_millis(80));
        }

        // Splash screen for the first second, like the website.
        let started = ctx.data(|d| d.get_temp::<Instant>(egui::Id::new("app_started"))).unwrap_or_else(|| {
            let now = Instant::now();
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("app_started"), now));
            now
        });
        let splash_elapsed = started.elapsed();
        if splash_elapsed < Duration::from_millis(1050) {
            self.splash_ui(ctx, splash_elapsed);
            ctx.request_repaint_after(Duration::from_millis(16));
            return;
        }

        self.header(ctx);

        // Keep the background glows, dust and micro-animations alive at ~30 fps.
        let now_time = ctx.input(|i| i.time) as f32;
        ctx.request_repaint_after(Duration::from_millis(33));

        // Page enter animation: slide up + fade + a soft veil, like the website .page.active.
        let mut page_at = Instant::now();
        let current_page = self.page;
        ctx.data_mut(|d| {
            if d.get_temp::<Page>(egui::Id::new("page_seen")) != Some(current_page) {
                d.insert_temp(egui::Id::new("page_seen"), current_page);
                d.insert_temp(egui::Id::new("page_at"), Instant::now());
            }
            if let Some(t) = d.get_temp::<Instant>(egui::Id::new("page_at")) {
                page_at = t;
            }
        });
        let anim_t = (page_at.elapsed().as_secs_f32() / 0.46).clamp(0.0, 1.0);
        let anim_e = ease_out_quint(anim_t);
        if anim_t < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG))
            .show(ctx, |ui| {
                paint_ambient(ui, now_time);
                paint_dot_grid(ui);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        centered(ui, |ui| {
                            ui.multiply_opacity(0.12 + 0.88 * anim_e);
                            ui.add_space(8.0 + (1.0 - anim_e) * 26.0);
                            match self.page {
                                Page::Home => self.page_home(ui),
                                Page::Product => self.page_product(ui),
                                Page::Cart => self.page_cart(ui),
                                Page::Wishlist => self.page_wishlist(ui),
                                Page::Testimoni => self.page_testimoni(ui),
                                Page::Notifs => self.page_notifs(ui),
                                Page::FreeCenter => self.page_free(ui),
                                Page::Chat => self.page_chat(ui),
                                Page::CekOrder => self.page_cek_order(ui),
                                Page::History => self.page_history(ui),
                                Page::Referral => self.page_referral(ui),
                                Page::Payment => self.page_payment(ui),
                                Page::Pending => self.page_pending(ui),
                                Page::Music => self.page_music(ui),
                                Page::Warna => self.page_warna(ui),
                                Page::Bebas => self.page_bebas(ui),
                            }
                            ui.add_space(16.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("© HoloStore").size(11.0).color(TEXT3));
                            });
                            ui.add_space(40.0);
                        });
                    });
                // Soft cross-fade veil so the page swap never feels abrupt.
                let veil = (1.0 - (page_at.elapsed().as_secs_f32() / 0.22).clamp(0.0, 1.0)).powi(2);
                if veil > 0.002 {
                    ui.painter().rect_filled(
                        ui.max_rect(),
                        CornerRadius::ZERO,
                        Color32::from_rgba_unmultiplied(6, 9, 8, (veil * 255.0) as u8),
                    );
                }
            });

        self.drawer_ui(ctx);
        self.auth_modal(ctx);
        self.account_modal(ctx);
        self.toast_ui(ctx);
    }
}

mod chrome;
mod icons;
mod logic;
mod motion;
mod pages_a;
mod pages_b;
mod pages_c;
mod pages_d;
mod pages_e;
mod splash;
mod widgets;
