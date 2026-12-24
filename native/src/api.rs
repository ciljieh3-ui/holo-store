//! Supabase REST / Auth / Edge Function client for the native app.
//! Uses the same public project and publishable key as the website.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const SUPABASE_URL: &str = "https://xmgmztkonjykriecsngn.supabase.co";
pub const SUPABASE_KEY: &str = "sb_publishable_9bmBGnVlKB4CD__t5P6GNA_NRfWNPS1";
pub const SITE_URL: &str = "https://ciljiehstore.vercel.app";
