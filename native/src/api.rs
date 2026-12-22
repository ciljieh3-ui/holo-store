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
}

pub fn music_search(q: &str) -> Result<Vec<MusicItem>, String> {
    let c = client();
    let resp = c
        .get(format!("{SITE_URL}/api/music/search"))
        .query(&[("q", q)])
        .header("Accept", "application/json")
        .send()
        .map_err(|e| format!("Koneksi gagal: {e}"))?;
    let v = finish(resp)?;
    let arr = v
        .get("results")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(arr
        .into_iter()
        .map(|r| MusicItem {
            id: r.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            title: r.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            channel: r.get("channel").and_then(|x| x.as_str()).unwrap_or("YouTube").to_string(),
            duration: r.get("duration").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
        .collect())
}

pub fn share_link() -> &'static str {
    SITE_URL
}
