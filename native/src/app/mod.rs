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
    self, format_rp, Broadcast, ChatMsg, FreeItem, MusicItem, OrderInfo, OrderRow, Product, Session, Voucher,
};

use widgets::*;

const BG: Color32 = Color32::from_rgb(10, 10, 10);
const CARD: Color32 = Color32::from_rgb(22, 22, 22);
const CARD2: Color32 = Color32::from_rgb(28, 28, 28);
const SURFACE: Color32 = Color32::from_rgb(46, 46, 46);
const BORDER: Color32 = Color32::from_rgb(42, 42, 42);
const BORDER2: Color32 = Color32::from_rgb(64, 64, 64);
const TEXT: Color32 = Color32::from_rgb(242, 242, 242);
const TEXT2: Color32 = Color32::from_rgb(184, 184, 184);
const TEXT3: Color32 = Color32::from_rgb(120, 120, 120);
const INK: Color32 = Color32::from_rgb(10, 10, 10);
const DANGER: Color32 = Color32::from_rgb(239, 68, 68);
const SUCCESS: Color32 = Color32::from_rgb(74, 222, 128);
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

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    cart: Vec<CartItem>,
    wishlist: Vec<String>,
    history: Vec<HistoryItem>,
    seen_notifs: Vec<String>,
    request_id: String,
}

enum Msg {
    Products(Result<Vec<Product>, String>),
    Broadcasts(Result<Vec<Broadcast>, String>),
    FreeItems(Result<Vec<FreeItem>, String>),
    Login(Result<Session, String>),
    Signup(Result<(Option<Session>, String), String>),
    ProfileUpdated(Result<Session, String>),
    Voucher(Result<Vec<Voucher>, String>),
    OrderCreated(Result<OrderInfo, String>),
    OrderStatus(Result<Option<OrderRow>, String>),
    SearchOrder(Result<Option<OrderRow>, String>),
    ChatInit(Result<String, String>),
    ChatMessages(Result<Vec<ChatMsg>, String>),
    ChatSent(Result<(), String>),
    Music(Result<Vec<MusicItem>, String>),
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

    toast: Option<(String, Instant)>,
}

// ───────────── eframe App ─────────────

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();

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
        if self.toast.is_some() || self.auth_busy || self.pay_busy || self.chat_sending {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        self.header(ctx);

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        centered(ui, |ui| {
                            ui.add_space(8.0);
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
                            }
                            ui.add_space(16.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("© HoloStore").size(11.0).color(TEXT3));
                            });
                            ui.add_space(40.0);
                        });
                    });
            });

        self.drawer_ui(ctx);
        self.auth_modal(ctx);
        self.account_modal(ctx);
        self.toast_ui(ctx);
    }
}

mod chrome;
mod logic;
mod pages_a;
mod pages_b;
mod pages_c;
mod widgets;
