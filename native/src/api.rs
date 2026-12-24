//! Supabase REST / Auth / Edge Function client for the native app.
//! Uses the same public project and publishable key as the website.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const SUPABASE_URL: &str = "https://xmgmztkonjykriecsngn.supabase.co";
pub const SUPABASE_KEY: &str = "sb_publishable_9bmBGnVlKB4CD__t5P6GNA_NRfWNPS1";
pub const SITE_URL: &str = "https://ciljiehstore.vercel.app";

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    pub user_id: String,
    pub email: String,
    pub display_name: String,
    pub expires_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Product {
    pub key: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub price: i64,
    pub image: String,
    pub tag: String,
    pub features: Vec<String>,
    pub sort_order: i64,
    pub is_custom: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Broadcast {
    pub id: String,
    pub title: String,
    pub message: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub cta_label: String,
    pub cta_url: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FreeItem {
    pub id: String,
    pub title: String,
    pub image_url: String,
    pub link_url: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrderRow {
    pub id: String,
    pub order_number: String,
    pub buyer_name: String,
    pub buyer_email: String,
    pub status: String,
    pub total: i64,
    pub created_at: String,
    #[serde(default)]
    pub admin_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Voucher {
    pub code: String,
    pub product_slug: String,
    pub discount_per_unit: i64,
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct OrderInfo {
    pub id: String,
    pub order_number: String,
    pub status: String,
    pub total: i64,
    pub subtotal: i64,
    pub discount_total: i64,
    pub items_text: String,
    pub name: String,
    pub email: String,
    pub method: String,
    #[serde(default)]
    pub has_bebas: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMsg {
    pub id: String,
    pub sender: String,
    pub body: String,
    pub image_path: Option<String>,
    pub created_at: String,
}

pub fn client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(25))
        .connect_timeout(std::time::Duration::from_secs(12))
        .user_agent("HoloStoreNative/0.2.0 (Android)")
        .build()
        .expect("http client")
}

fn err_text(v: &Value) -> String {
    for k in [
        "msg",
        "error_description",
        "message",
        "error",
        "hint",
        "details",
    ] {
        if let Some(s) = v.get(k).and_then(|x| x.as_str()) {
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    v.to_string()
}

fn finish(resp: reqwest::blocking::Response) -> Result<Value, String> {
    let status = resp.status();
    let text = resp.text().unwrap_or_default();
    let v: Value = if text.trim().is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    };
    if status.is_success() {
        Ok(v)
    } else if let Value::String(s) = &v {
        Err(format!("HTTP {}: {}", status.as_u16(), s.chars().take(200).collect::<String>()))
    } else {
        Err(err_text(&v))
    }
}

fn get(path: &str, token: Option<&str>) -> Result<Value, String> {
    let c = client();
    let mut r = c
        .get(format!("{SUPABASE_URL}{path}"))
        .header("apikey", SUPABASE_KEY);
    r = match token {
        Some(t) => r.header("Authorization", format!("Bearer {t}")),
        None => r.header("Authorization", format!("Bearer {SUPABASE_KEY}")),
    };
    finish(r.send().map_err(|e| format!("Koneksi gagal: {e}"))?)
}

fn send_json(
    method: reqwest::Method,
    url: &str,
    token: Option<&str>,
    body: &Value,
    extra: &[(&str, &str)],
) -> Result<Value, String> {
    let c = client();
    let mut r = c
        .request(method, url)
        .header("apikey", SUPABASE_KEY)
        .header("Content-Type", "application/json")
        .json(body);
    r = match token {
        Some(t) => r.header("Authorization", format!("Bearer {t}")),
        None => r.header("Authorization", format!("Bearer {SUPABASE_KEY}")),
    };
    for (k, v) in extra {
        r = r.header(*k, *v);
    }
    finish(r.send().map_err(|e| format!("Koneksi gagal: {e}"))?)
}

fn parse_session(v: &Value) -> Option<Session> {
    let access = v.get("access_token")?.as_str()?.to_string();
    let refresh = v
        .get("refresh_token")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let user = v.get("user")?;
    let user_id = user.get("id")?.as_str()?.to_string();
    let email = user
        .get("email")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let meta = user.get("user_metadata").cloned().unwrap_or(Value::Null);
    let display_name = ["display_name", "full_name", "name"]
        .iter()
        .find_map(|k| meta.get(*k).and_then(|x| x.as_str()).map(|s| s.to_string()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| email.split('@').next().unwrap_or("Pelanggan").to_string());
    let now = now_secs();
    let expires_at = v
        .get("expires_at")
        .and_then(|x| x.as_i64())
        .or_else(|| v.get("expires_in").and_then(|x| x.as_i64()).map(|s| now + s))
        .unwrap_or(now + 3600);
    Some(Session {
        access_token: access,
        refresh_token: refresh,
        user_id,
        email,
        display_name,
        expires_at,
    })
}

pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn format_rp(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

// ───────────────────────── auth ─────────────────────────

pub fn login(email: &str, password: &str) -> Result<Session, String> {
    let v = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/auth/v1/token?grant_type=password"),
        None,
        &json!({ "email": email, "password": password }),
        &[],
    )?;
    parse_session(&v).ok_or_else(|| "Respons login tidak lengkap.".to_string())
}

/// Returns the session when Supabase logged in immediately, otherwise a
/// message that tells the user to confirm the email first.
pub fn signup(email: &str, password: &str, name: &str) -> Result<(Option<Session>, String), String> {
    let v = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/auth/v1/signup"),
        None,
        &json!({
            "email": email,
            "password": password,
            "data": { "display_name": name }
        }),
        &[],
    )?;
    if let Some(s) = parse_session(&v) {
        return Ok((Some(s), String::new()));
    }
    let identities = v
        .get("user")
        .and_then(|u| u.get("identities"))
        .and_then(|i| i.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false);
    if identities {
        return Err("Email sudah terdaftar. Silakan masuk.".to_string());
    }
    Ok((
        None,
        "Akun dibuat. Buka link konfirmasi di email kamu, lalu masuk.".to_string(),
    ))
}

pub fn refresh_session(session: &Session) -> Result<Session, String> {
    let v = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/auth/v1/token?grant_type=refresh_token"),
        None,
        &json!({ "refresh_token": session.refresh_token }),
        &[],
    )?;
    parse_session(&v).ok_or_else(|| "Sesi tidak dapat diperpanjang.".to_string())
}

pub fn logout(session: &Session) {
    let _ = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/auth/v1/logout"),
        Some(&session.access_token),
        &json!({}),
        &[],
    );
}

pub fn fetch_user(session: &Session) -> Result<Session, String> {
    let v = get("/auth/v1/user", Some(&session.access_token))?;
    let mut s = session.clone();
    if let Some(email) = v.get("email").and_then(|x| x.as_str()) {
        s.email = email.to_string();
    }
    let meta = v.get("user_metadata").cloned().unwrap_or(Value::Null);
    if let Some(n) = ["display_name", "full_name", "name"]
        .iter()
        .find_map(|k| meta.get(*k).and_then(|x| x.as_str()))
    {
        s.display_name = n.to_string();
    }
    Ok(s)
}

pub fn update_user(session: &Session, body: &Value) -> Result<Session, String> {
    let c = client();
    let r = c
        .put(format!("{SUPABASE_URL}/auth/v1/user"))
        .header("apikey", SUPABASE_KEY)
        .header("Authorization", format!("Bearer {}", session.access_token))
        .header("Content-Type", "application/json")
        .json(body);
    let v = finish(r.send().map_err(|e| format!("Koneksi gagal: {e}"))?)?;
    let mut s = session.clone();
    if let Some(email) = v.get("email").and_then(|x| x.as_str()) {
        s.email = email.to_string();
    }
    let meta = v.get("user_metadata").cloned().unwrap_or(Value::Null);
    if let Some(n) = ["display_name", "full_name", "name"]
        .iter()
        .find_map(|k| meta.get(*k).and_then(|x| x.as_str()))
    {
        s.display_name = n.to_string();
    }
    Ok(s)
}

// ───────────────────────── catalog ─────────────────────────

fn media_url(path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    if path.starts_with("http://") || path.starts_with("https://") {
        return path.to_string();
    }
    format!("{SUPABASE_URL}/storage/v1/object/public/product-media/{path}")
}

pub fn fetch_products() -> Result<Vec<Product>, String> {
    let v = get(
        "/rest/v1/products?select=id,slug,legacy_key,name,description,price,image_path,tag,features,sort_order,is_active&is_active=eq.true&order=sort_order.asc",
        None,
    )?;
    let arr = v.as_array().cloned().unwrap_or_default();
    let mut out = Vec::new();
    for row in arr {
        let slug = row
            .get("slug")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let key = row
            .get("legacy_key")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| slug.clone());
        let features = row
            .get("features")
            .and_then(|x| x.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        out.push(Product {
            is_custom: key == "bebasrequest",
            key,
            slug,
            name: row
                .get("name")
                .and_then(|x| x.as_str())
                .unwrap_or("Produk")
                .to_string(),
            description: row
                .get("description")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            price: row.get("price").and_then(|x| x.as_i64()).unwrap_or(0),
            image: media_url(
                row.get("image_path")
                    .and_then(|x| x.as_str())
                    .unwrap_or(""),
            ),
            tag: row
                .get("tag")
                .and_then(|x| x.as_str())
                .unwrap_or("PRODUK")
                .to_string(),
            features,
            sort_order: row.get("sort_order").and_then(|x| x.as_i64()).unwrap_or(0),
        });
    }
    if out.is_empty() {
        return Err("Belum ada produk aktif.".to_string());
    }
    Ok(out)
}

pub fn fetch_broadcasts() -> Result<Vec<Broadcast>, String> {
    let v = get(
        "/rest/v1/broadcasts?select=id,title,message,type,icon,cta_label,cta_url,is_active,created_at&is_active=eq.true&order=created_at.desc&limit=50",
        None,
    )?;
    Ok(v.as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|r| Broadcast {
            id: r.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            title: r.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            message: r.get("message").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            kind: r.get("type").and_then(|x| x.as_str()).unwrap_or("info").to_string(),
            cta_label: r.get("cta_label").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            cta_url: r.get("cta_url").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            created_at: r.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
        .collect())
}

pub fn fetch_free_items() -> Result<Vec<FreeItem>, String> {
    let v = get(
        "/rest/v1/free_items?select=id,title,image_url,link_url,created_at&is_active=eq.true&order=created_at.desc&limit=100",
        None,
    )?;
    Ok(v.as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|r| FreeItem {
            id: r.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            title: r.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            image_url: r.get("image_url").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            link_url: r.get("link_url").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            created_at: r.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
        .collect())
}

pub fn fetch_vouchers(token: &str) -> Result<Vec<Voucher>, String> {
    let v = get(
        "/rest/v1/vouchers?select=code,product_slug,discount_per_unit,label&is_active=eq.true",
        Some(token),
    )?;
    Ok(v.as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|r| Voucher {
            code: r.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            product_slug: r.get("product_slug").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            discount_per_unit: r.get("discount_per_unit").and_then(|x| x.as_i64()).unwrap_or(0),
            label: r.get("label").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
        .collect())
}

// ───────────────────────── orders ─────────────────────────

pub fn create_order(
    token: &str,
    name: &str,
    email: &str,
    method: &str,
    request_id: &str,
    voucher_code: &str,
    items: &[(String, String, u32)], // (slug, display name, qty)
    has_bebas: bool,
) -> Result<OrderInfo, String> {
    let body = json!({
        "buyer_name": name,
        "buyer_email": email,
        "payment_method": method,
        "client_request_id": request_id,
        "voucher_code": voucher_code,
        "items": items.iter().map(|(slug, _, qty)| json!({ "slug": slug, "quantity": qty })).collect::<Vec<_>>(),
    });
    let v = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/functions/v1/create-order"),
        Some(token),
        &body,
        &[],
    )?;
    let o = v
        .get("order")
        .cloned()
        .ok_or_else(|| err_text(&v))?;
    Ok(OrderInfo {
        id: o.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        order_number: o.get("order_number").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        status: o.get("status").and_then(|x| x.as_str()).unwrap_or("pending").to_string(),
        total: o.get("total").and_then(|x| x.as_i64()).unwrap_or(0),
        subtotal: o.get("subtotal").and_then(|x| x.as_i64()).unwrap_or(0),
        discount_total: o.get("discount_total").and_then(|x| x.as_i64()).unwrap_or(0),
        items_text: items
            .iter()
            .map(|(_, name, qty)| {
                if *qty > 1 {
                    format!("{name} (x{qty})")
                } else {
                    name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", "),
        name: name.to_string(),
        email: email.to_string(),
        method: method.to_string(),
        has_bebas,
    })
}

pub fn fetch_order(token: &str, order_uuid: &str) -> Result<Option<OrderRow>, String> {
    let v = get(
        &format!("/rest/v1/orders?select=id,order_number,buyer_name,buyer_email,status,total,admin_note,created_at&id=eq.{order_uuid}"),
        Some(token),
    )?;
    Ok(v.as_array().and_then(|a| a.first()).map(order_from_row))
}

fn order_from_row(r: &Value) -> OrderRow {
    OrderRow {
        id: r.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        order_number: r.get("order_number").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        buyer_name: r.get("buyer_name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        buyer_email: r.get("buyer_email").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        status: r.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        total: r.get("total").and_then(|x| x.as_i64()).unwrap_or(0),
        created_at: r.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        admin_note: r.get("admin_note").and_then(|x| x.as_str()).unwrap_or("").to_string(),
    }
}

pub fn search_order(order_number: &str, email: &str, token: Option<&str>) -> Result<Option<OrderRow>, String> {
    let oid = order_number.trim().to_uppercase();
    let em = email.trim().to_lowercase();
    let v = get(
        &format!("/rest/v1/orders?select=id,order_number,buyer_name,buyer_email,status,total,created_at&order_number=eq.{oid}&buyer_email=eq.{em}"),
        token,
    )?;
    Ok(v.as_array().and_then(|a| a.first()).map(order_from_row))
}

// ───────────────────────── chat ─────────────────────────

pub fn chat_thread(token: &str, user_id: &str, display_name: &str) -> Result<String, String> {
    let v = get(
        &format!("/rest/v1/chat_threads?select=id,user_id,display_name,unread_user&user_id=eq.{user_id}"),
        Some(token),
    )?;
    if let Some(id) = v
        .as_array()
        .and_then(|a| a.first())
        .and_then(|r| r.get("id"))
        .and_then(|x| x.as_str())
    {
        return Ok(id.to_string());
    }
    let created = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/rest/v1/chat_threads"),
        Some(token),
        &json!({ "user_id": user_id, "display_name": display_name }),
        &[("Prefer", "return=representation")],
    )?;
    created
        .as_array()
        .and_then(|a| a.first())
        .and_then(|r| r.get("id"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| err_text(&created))
}

pub fn chat_messages(token: &str, thread_id: &str) -> Result<Vec<ChatMsg>, String> {
    let v = get(
        &format!("/rest/v1/chat_messages?select=id,thread_id,user_id,sender,body,image_path,created_at&thread_id=eq.{thread_id}&order=created_at.asc&limit=200"),
        Some(token),
    )?;
    Ok(v.as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|r| ChatMsg {
            id: r.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            sender: r.get("sender").and_then(|x| x.as_str()).unwrap_or("customer").to_string(),
            body: r.get("body").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            image_path: r.get("image_path").and_then(|x| x.as_str()).map(|s| s.to_string()),
            created_at: r.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
        .collect())
}

pub fn send_chat(token: &str, thread_id: &str, user_id: &str, body: &str) -> Result<(), String> {
    let _ = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/rest/v1/chat_messages"),
        Some(token),
        &json!({
            "thread_id": thread_id,
            "user_id": user_id,
            "sender": "customer",
            "body": body,
            "image_path": null
        }),
        &[("Prefer", "return=minimal")],
    )?;
    Ok(())
}

pub fn mark_chat_read(token: &str, thread_id: &str) {
    let _ = send_json(
        reqwest::Method::PATCH,
        &format!("{SUPABASE_URL}/rest/v1/chat_threads?id=eq.{thread_id}"),
        Some(token),
        &json!({ "unread_user": 0 }),
        &[("Prefer", "return=minimal")],
    );
}

// ───────────────────────── music search (same public API as the site) ─────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MusicItem {
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration: String,
    #[serde(default)]
    pub thumbnail: String,
}

fn collect_music_videos(v: &Value, out: &mut Vec<MusicItem>) {
    if out.len() >= 20 {
        return;
    }
    match v {
        Value::Array(arr) => {
            for x in arr {
                if out.len() >= 20 {
                    return;
                }
                collect_music_videos(x, out);
            }
        }
        Value::Object(map) => {
            if let Some(r) = map.get("videoRenderer") {
                if let Some(id) = r.get("videoId").and_then(|x| x.as_str()) {
                    if !out.iter().any(|o| o.id == id) {
                        let title = r
                            .pointer("/title/runs/0/text")
                            .or_else(|| r.pointer("/title/simpleText"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string();
                        let channel = r
                            .pointer("/ownerText/runs/0/text")
                            .or_else(|| r.pointer("/longBylineText/runs/0/text"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("YouTube")
                            .to_string();
                        let duration = r
                            .pointer("/lengthText/simpleText")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string();
                        let thumbs = r
                            .pointer("/thumbnail/thumbnails")
                            .and_then(|x| x.as_array())
                            .cloned()
                            .unwrap_or_default();
                        let thumbnail = thumbs
                            .last()
                            .and_then(|t| t.get("url").and_then(|x| x.as_str()))
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| format!("https://i.ytimg.com/vi/{}/mqdefault.jpg", id));
                        out.push(MusicItem {
                            id: id.to_string(),
                            title,
                            channel,
                            duration,
                            thumbnail,
                        });
                    }
                }
            }
            for (_, val) in map {
                if out.len() >= 20 {
                    return;
                }
                collect_music_videos(val, out);
            }
        }
        _ => {}
    }
}

pub fn music_search(q: &str) -> Result<Vec<MusicItem>, String> {
    let c = client();
    let resp = c
        .post("https://www.youtube.com/youtubei/v1/search?prettyPrint=false")
        .header("Content-Type", "application/json")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/120 Safari/537.36")
        .json(&json!({
            "context": { "client": { "clientName": "WEB", "clientVersion": "2.20240101.00.00", "hl": "en", "gl": "US" } },
            "query": q
        }))
        .send()
        .map_err(|e| format!("Koneksi gagal: {e}"))?;
    let v = finish(resp)?;
    let mut out = Vec::new();
    collect_music_videos(&v, &mut out);
    if out.is_empty() {
        return Err("Lagu tidak ditemukan.".to_string());
    }
    Ok(out)
}

pub fn share_link() -> &'static str {
    SITE_URL
}

// ───────────────────────── uploads, submissions, notifications ─────────────────────────

/// Uploads raw bytes to a public Supabase Storage bucket (same call as the
/// website: storage.from(bucket).upload(path, file, { upsert: false })).
pub fn upload_object(
    bucket: &str,
    path: &str,
    token: &str,
    content_type: &str,
    bytes: Vec<u8>,
) -> Result<(), String> {
    let c = client();
    let r = c
        .post(format!("{SUPABASE_URL}/storage/v1/object/{bucket}/{path}"))
        .header("apikey", SUPABASE_KEY)
        .header("Authorization", format!("Bearer {token}"))
        .header("Content-Type", content_type)
        .header("x-upsert", "false")
        .body(bytes);
    finish(r.send().map_err(|e| format!("Koneksi gagal: {e}"))?)?;
    Ok(())
}

pub fn insert_payment_submission(
    token: &str,
    order_id: &str,
    user_id: &str,
    storage_path: &str,
) -> Result<(), String> {
    let _ = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/rest/v1/payment_submissions"),
        Some(token),
        &json!({
            "order_id": order_id,
            "user_id": user_id,
            "storage_path": storage_path,
            "status": "pending"
        }),
        &[("Prefer", "return=minimal")],
    )?;
    Ok(())
}

/// Calls the `notify-order` Edge Function so the admin gets the Telegram alert.
pub fn notify_order(token: &str, order_id: &str) -> Result<(), String> {
    let _ = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/functions/v1/notify-order"),
        Some(token),
        &json!({ "order_id": order_id }),
        &[],
    )?;
    Ok(())
}

/// Sends a chat message that can carry an uploaded image path.
pub fn send_chat_with_image(
    token: &str,
    thread_id: &str,
    user_id: &str,
    body: &str,
    image_path: Option<&str>,
) -> Result<(), String> {
    let _ = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/rest/v1/chat_messages"),
        Some(token),
        &json!({
            "thread_id": thread_id,
            "user_id": user_id,
            "sender": "customer",
            "body": body,
            "image_path": image_path
        }),
        &[("Prefer", "return=minimal")],
    )?;
    Ok(())
}

/// Saves the Warna request to the `bebas_color_requests` table when the table
/// exists (same as website; failure is tolerated and chat is used instead).
pub fn upsert_warna_request(
    token: &str,
    order_number: &str,
    user_id: &str,
    product_type: &str,
    color_name: &str,
    color_hex: &str,
    notes: &str,
) -> Result<(), String> {
    let _ = send_json(
        reqwest::Method::POST,
        &format!("{SUPABASE_URL}/rest/v1/bebas_color_requests"),
        Some(token),
        &json!({
            "order_number": order_number,
            "user_id": user_id,
            "product_type": product_type,
            "color_name": color_name,
            "color_hex": color_hex,
            "notes": notes,
            "status": "pending"
        }),
        &[
            ("Prefer", "resolution=merge-duplicates,return=minimal"),
            ("on_conflict", "order_number"),
        ],
    )?;
    Ok(())
}

/// Verified orders of the logged-in user (RLS scoped), newest first. Used by
/// the Top Pembeli page like the website leaderboard.
pub fn fetch_my_verified_orders(token: &str) -> Result<Vec<OrderRow>, String> {
    let v = get(
        "/rest/v1/orders?select=id,order_number,buyer_name,buyer_email,status,total,created_at&status=in.(paid,processing,completed)&order=created_at.desc&limit=300",
        Some(token),
    )?;
    Ok(v.as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|r| order_from_row(&r))
        .collect())
}

// ───────────────────────── date helpers ─────────────────────────

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn month_key_of(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let (y, m, _) = civil_from_days(days);
    format!("{y:04}-{m:02}")
}

/// Current month as "YYYY-MM" (UTC).
pub fn current_month_key() -> String {
    month_key_of(now_secs())
}

pub fn current_month_label() -> String {
    let days = now_secs().div_euclid(86400);
    let (y, m, _) = civil_from_days(days);
    let names = [
        "Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September",
        "Oktober", "November", "Desember",
    ];
    format!("{} {y}", names[(m - 1).clamp(0, 11) as usize])
}

/// Parses "YYYY-MM-DDTHH:MM:SS..." (Supabase timestamptz, UTC) to unix seconds.
pub fn parse_iso_secs(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let mo: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    let h: i64 = s.get(11..13)?.parse().ok()?;
    let mi: i64 = s.get(14..16)?.parse().ok()?;
    let se: i64 = s.get(17..19)?.parse().ok()?;
    Some(days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + se)
}

pub fn month_key_of_iso(s: &str) -> String {
    parse_iso_secs(s).map(month_key_of).unwrap_or_default()
}

pub fn time_ago_iso(s: &str) -> String {
    let Some(t) = parse_iso_secs(s) else {
        return String::new();
    };
    let d = (now_secs() - t).max(0);
    if d < 60 {
        "Baru saja".into()
    } else if d < 3600 {
        format!("{}m lalu", d / 60)
    } else if d < 86400 {
        format!("{}j lalu", d / 3600)
    } else {
        format!("{}h lalu", d / 86400)
    }
}

// ───────────────────────── music stream + lyrics (like Square) ─────────────────────────

/// Resolves a YouTube audio stream (MP4/AAC, itag 140) with the same InnerTube
/// client family Square uses, then downloads it to `dest`.
pub fn download_music_audio(video_id: &str, dest: &std::path::Path) -> Result<f64, String> {
    let c = client();
    let body = json!({
        "context": { "client": {
            "clientName": "ANDROID_VR",
            "clientVersion": "1.62.27",
            "androidSdkVersion": 32,
            "osName": "Android",
            "osVersion": "12",
            "deviceMake": "Oculus",
            "deviceModel": "Quest 3",
            "hl": "en",
            "gl": "US"
        }},
        "videoId": video_id,
        "contentCheckOk": true,
        "racyCheckOk": true
    });
    let resp = c
        .post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
        .header("Content-Type", "application/json")
        .header(
            "User-Agent",
            "com.google.android.apps.youtube.vr.oculus/1.62.27 (Linux; U; Android 12; GB) gzip",
        )
        .json(&body)
        .send()
        .map_err(|e| format!("Koneksi gagal: {e}"))?;
    let v = finish(resp)?;
    let status = v
        .pointer("/playabilityStatus/status")
        .and_then(|x| x.as_str())
        .unwrap_or("");
    if !status.is_empty() && status != "OK" {
        let reason = v
            .pointer("/playabilityStatus/reason")
            .and_then(|x| x.as_str())
            .unwrap_or("Video tidak bisa diputar");
        return Err(reason.to_string());
    }
    let duration = v
        .pointer("/videoDetails/lengthSeconds")
        .and_then(|x| {
            x.as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .or_else(|| x.as_f64())
        })
        .unwrap_or(0.0);
    let formats = v
        .pointer("/streamingData/adaptiveFormats")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    let mut best: Option<(i64, String)> = None;
    for f in formats {
        let mime = f.get("mimeType").and_then(|x| x.as_str()).unwrap_or("");
        if !mime.starts_with("audio/mp4") {
            continue;
        }
        let Some(url) = f.get("url").and_then(|x| x.as_str()) else {
            continue;
        };
        let bitrate = f.get("bitrate").and_then(|x| x.as_i64()).unwrap_or(0);
        if best.as_ref().map(|(b, _)| bitrate > *b).unwrap_or(true) {
            best = Some((bitrate, url.to_string()));
        }
    }
    let Some((_, url)) = best else {
        return Err("Stream audio tidak tersedia untuk lagu ini.".into());
    };
    let resp = c
        .get(&url)
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .map_err(|e| format!("Koneksi gagal: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Audio gagal diunduh (HTTP {}).", resp.status().as_u16()));
    }
    let bytes = resp
        .bytes()
        .map_err(|e| format!("Audio gagal diunduh: {e}"))?;
    if bytes.is_empty() {
        return Err("Audio kosong.".into());
    }
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(dest, &bytes).map_err(|e| format!("File audio: {e}"))?;
    Ok(duration)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LyricLine {
    pub t: f64,
    pub text: String,
}

fn lyric_candidates(title: &str, channel: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut add = |track: &str, artist: &str| {
        let t = track.trim().to_string();
        let a = artist.trim().to_string();
        if t.is_empty() {
            return;
        }
        if !out.iter().any(|(x, y)| *x == t && *y == a) {
            out.push((t, a));
        }
    };
    let t = title.trim();
    let c = channel.trim();
    let parts: Vec<&str> = t.split(" - ").collect();
    if parts.len() > 1 {
        add(parts[1], parts[0]);
        add(parts[1], "");
        add(parts[0], parts[1]);
    }
    add(t, c);
    add(t, "");
    let clean = strip_parens(t);
    if clean != t {
        add(&clean, c);
        add(&clean, "");
    }
    if !c.is_empty() {
        add(c, "");
    }
    out
}

fn strip_parens(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for ch in s.chars() {
        match ch {
            '(' => depth += 1,
            ')' => {
                if depth > 0 {
                    depth -= 1;
                }
            }
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// Parses LRC (enhanced or plain timestamps) into timed lines.
pub fn parse_lrc(text: &str) -> Vec<LyricLine> {
    let mut out: Vec<LyricLine> = Vec::new();
    for raw in text.lines() {
        let mut times: Vec<f64> = Vec::new();
        let mut text_part = String::new();
        let mut rest = raw.trim();
        // Leading [mm:ss.xx] timestamps (a line can carry several).
        loop {
            if let Some(after) = rest.strip_prefix('[') {
                if let Some(end) = after.find(']') {
                    let tag = &after[..end];
                    if let Some(t) = parse_stamp(tag) {
                        times.push(t);
                        rest = &after[end + 1..];
                        continue;
                    }
                }
            }
            break;
        }
        // Remove enhanced <mm:ss.xx> word timestamps.
        let mut i = 0;
        let chars: Vec<char> = rest.chars().collect();
        while i < chars.len() {
            if chars[i] == '<' {
                let mut j = i + 1;
                let mut tag = String::new();
                while j < chars.len() && chars[j] != '>' {
                    tag.push(chars[j]);
                    j += 1;
                }
                if j < chars.len() && parse_stamp(&tag).is_some() {
                    i = j + 1;
                    continue;
                }
            }
            text_part.push(chars[i]);
            i += 1;
        }
        let text_part = text_part.trim().to_string();
        if text_part.is_empty() || times.is_empty() {
            continue;
        }
        for t in times {
            out.push(LyricLine {
                t,
                text: text_part.clone(),
            });
        }
    }
    out.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn parse_stamp(tag: &str) -> Option<f64> {
    let (m, s) = tag.split_once(':')?;
    let m: f64 = m.trim().parse().ok()?;
    let s: f64 = s.trim().parse().ok()?;
    Some(m * 60.0 + s)
}

/// Looks up synced lyrics on LRCLIB (same source Square uses for YouTube Music).
/// Returns (lines, was_plain).
pub fn fetch_lyrics(title: &str, channel: &str) -> Result<(Vec<LyricLine>, bool), String> {
    let c = client();
    for (track, artist) in lyric_candidates(title, channel) {
        let resp = c
            .get("https://lrclib.net/api/search")
            .query(&[("track_name", track.as_str()), ("artist_name", artist.as_str())])
            .header("User-Agent", "HoloStore/1.0")
            .header("Accept", "application/json")
            .send();
        let Ok(resp) = resp else { continue };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(v) = resp.json::<Value>() else { continue };
        let arr = v.as_array().cloned().unwrap_or_default();
        let mut plain: Option<String> = None;
        for item in arr {
            let synced = item
                .get("syncedLyrics")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            if !synced.trim().is_empty() {
                let lines = parse_lrc(&synced);
                if !lines.is_empty() {
                    return Ok((lines, false));
                }
            }
            if plain.is_none() {
                let p = item
                    .get("plainLyrics")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                if !p.trim().is_empty() {
                    plain = Some(p);
                }
            }
        }
        if let Some(p) = plain {
            let lines: Vec<LyricLine> = p
                .lines()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .enumerate()
                .map(|(i, s)| LyricLine {
                    t: i as f64 * 5.0,
                    text: s.to_string(),
                })
                .collect();
            if !lines.is_empty() {
                return Ok((lines, true));
            }
        }
    }
    Err("Lirik tidak ditemukan.".into())
}
