//! MCP (Model Context Protocol) endpoint.
//!
//! Everything under this module is reachable only when `[mcp] enabled = true`
//! in `Config.toml`. With the flag off, `main.rs` registers no MCP route, spawns
//! no precache task and builds no cache, so the eight existing REST endpoints
//! run exactly as they did before this module existed.
//!
//! The cache lives here rather than in `service/soap.rs` on purpose: caching at
//! the SOAP layer would silently change all eight existing endpoints, whose
//! consumers expect a live read on every call.

pub mod admin;
pub mod cache;
pub mod export;
pub mod index;
pub mod invoices;
pub mod oauth;
pub mod orders;
pub mod precache;
pub mod store;
pub mod tools;

/// Header carrying the caller's Octopus authentication code.
///
/// Deliberately **not** `Authorization`: `rmcp-actix-web` forwards
/// `Authorization` to MCP services, and its own docs warn that passing those
/// upstream (the proxy pattern) violates the MCP spec.
pub const AUTHCODE_HEADER: &str = "X-Authcode";

/// Header carrying the caller's partner id (`pid`), fixed per user.
pub const PID_HEADER: &str = "X-Pid";

/// Renders an authcode as `FFD3…0E37` — first four and last four characters.
///
/// The full code must never reach a log line, a cache key, a dashboard response
/// or an error message, so every place that wants to identify a caller goes
/// through this. Short codes are masked wholesale rather than leaked.
pub fn mask_authcode(authcode: &str) -> String {
    let chars: Vec<char> = authcode.chars().collect();
    if chars.len() < 12 {
        // Too short to reveal 8 of its characters without giving most of it away.
        return "…".repeat(chars.len().min(4))
    }
    let head: String = chars.iter().take(4).collect();
    let tail: String = chars.iter().skip(chars.len() - 4).collect();
    format!("{}…{}", head, tail)
}


/// Compares two secrets without leaking their common prefix through timing.
///
/// Lives here rather than in one of its callers because there are now two — the
/// `/admin` token check and the OAuth client-secret check — and a codebase with
/// two hand-written constant-time comparisons is a codebase where one of them
/// eventually stops being constant-time.
pub fn secrets_match(provided: &str, expected: &str) -> bool {
    let provided = provided.as_bytes();
    let expected = expected.as_bytes();
    // Length is not secret; comparing unequal lengths byte-wise would be, so
    // fold the length check into the same constant-time result.
    let mut difference = (provided.len() ^ expected.len()) as u8;
    for index in 0..provided.len().max(expected.len()) {
        let left = provided.get(index).copied().unwrap_or(0);
        let right = expected.get(index).copied().unwrap_or(0);
        difference |= left ^ right;
    }
    difference == 0
}


/// Per-request caller identity, lifted out of the HTTP headers by the
/// `on_request` hook and read back inside the tools through
/// `RequestContext::extensions`.
#[derive(Clone, Debug)]
pub struct McpAuth {
    pub authcode: String,
    pub pid: i64,
    /// Whether this caller may place orders. `true` for an `X-Authcode` caller,
    /// who holds the code `/post-order` already accepts; for an OAuth caller it
    /// is the connector's "Allow orders" switch, because there the code was
    /// handed to the connector by someone signing in, not presented by the caller.
    /// `[mcp] orders_enabled` gates both, separately, and an `orders`-scoped
    /// authcode rule in the blocklist (`blocklist::refuse_order`) gates the
    /// code itself, whichever way it arrived.
    pub can_order: bool
}

impl McpAuth {
    /// The caller's masked identity, safe to log.
    pub fn masked(&self) -> String {
        format!("{} pid={}", mask_authcode(&self.authcode), self.pid)
    }
}


#[cfg(test)]
mod tests {
    use super::{mask_authcode, secrets_match};

    #[test]
    fn secret_comparison_accepts_only_an_exact_match() {
        assert!(secrets_match("s3cret-token", "s3cret-token"));
        assert!(!secrets_match("s3cret-token", "s3cret-toke"));
        assert!(!secrets_match("s3cret-token", "s3cret-tokenn"));
        assert!(!secrets_match("", "s3cret-token"));
        assert!(!secrets_match("s3cret-token", ""));
    }

    #[test]
    fn masks_all_but_first_and_last_four() {
        assert_eq!(mask_authcode("FFD3ABCDEF120E37"), "FFD3…0E37");
    }

    #[test]
    fn short_codes_are_masked_wholesale() {
        // Nothing of a short code is revealed: 8 visible characters out of 10
        // would be a leak, not a mask.
        assert_eq!(mask_authcode("SHORT12345"), "…………");
        assert_eq!(mask_authcode(""), "");
    }
}
