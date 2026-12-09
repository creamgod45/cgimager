//! PHP `FileDropToken`: one ticket per upload in the session, carrying the owner and the file's
//! metadata so chunk requests needn't trust the browser.

use laravel::session::Session;
use serde_json::{Map, Value, json};
use subtle::ConstantTimeEq;

const SESSION_KEY: &str = "cg_filedrop_tickets";

/// 一張票最長活多久（秒）
const TTL: i64 = 7200;

/// 同時允許存在的票數上限，避免 session 無限膨脹
const MAX_TICKETS: usize = 40;

fn now() -> i64 {
    laravel::time::Timestamp::now().as_second()
}

fn expires_at(ticket: &Value) -> i64 {
    ticket["expires_at"].as_i64().unwrap_or(0)
}

fn all(session: &Session) -> Map<String, Value> {
    session.get::<Map<String, Value>>(SESSION_KEY).unwrap_or_default()
}

/// A new ticket: `(upload id, token)`.
pub(super) fn issue(session: &Session, meta: Value) -> (String, String) {
    let now = now();
    let mut tickets: Map<String, Value> = all(session)
        .into_iter()
        .filter(|(_, ticket)| expires_at(ticket) > now)
        .collect();
    if tickets.len() >= MAX_TICKETS
        && let Some(oldest) = tickets
            .iter()
            .min_by_key(|(_, ticket)| expires_at(ticket))
            .map(|(key, _)| key.clone())
    {
        tickets.remove(&oldest);
    }
    let upload_id = laravel::str::uuid().to_string();
    let token = laravel::str::random(64);
    tickets.insert(
        upload_id.clone(),
        json!({ "token": token, "expires_at": now + TTL, "received": 0, "meta": meta }),
    );
    session.put(SESSION_KEY, tickets);
    (upload_id, token)
}

/// The ticket when the token matches and hasn't expired.
pub(super) fn verify(session: &Session, upload_id: &str, token: &str) -> Option<Value> {
    let ticket = all(session).remove(upload_id)?;
    let expected = ticket["token"].as_str().unwrap_or_default();
    let matches: bool = expected.as_bytes().ct_eq(token.as_bytes()).into();
    (expires_at(&ticket) > now() && matches).then_some(ticket)
}

pub(super) fn advance(session: &Session, upload_id: &str, received: u64) {
    let mut tickets = all(session);
    if let Some(ticket) = tickets.get_mut(upload_id) {
        ticket["received"] = received.into();
        session.put(SESSION_KEY, tickets);
    }
}

pub(super) fn revoke(session: &Session, upload_id: &str) {
    let mut tickets = all(session);
    tickets.remove(upload_id);
    session.put(SESSION_KEY, tickets);
}
