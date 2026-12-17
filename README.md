# HoloStore (Rust + Axum)

Situs HoloStore dengan server ringan Rust/Axum. HTML, CSS, dan JS dipisah.
Data (login, order, chat, voucher) tetap memakai Supabase.

## Isi

- `server/` - server Rust (Axum 0.7)
  - `src/main.rs` - route `/api/health` + file statis dari folder `web`
  - `Cargo.toml`, `Cargo.lock`
- `web/` - file situs
  - `index.html`
  - `css/app.css`
  - `js/app.js`

## Cara jalan (lokal)

Butuh Rust (https://rustup.rs). Jalankan dari folder paling atas repo:

```bash
cargo run --release --manifest-path server/Cargo.toml
```

Atau dari folder `server`:

```bash
cd server
WEB_DIR=../web cargo run --release
```

Buka http://localhost:3000

Port bisa diganti lewat env `PORT`. Folder web diatur lewat env `WEB_DIR`
(default `web`, relatif ke folder tempat perintah dijalankan).

## Deploy

```bash
cd server
cargo build --release
```

Binary ada di `server/target/release/holostore-server`.
Jalankan dari folder paling atas repo (atau set `WEB_DIR` ke folder `web`).

## Catatan

Edge Function Supabase (`notify-order`, `telegram-webhook`, `create-order`,
`bootstrap-admin`) tetap ada di project Supabase, bukan di repo ini.
