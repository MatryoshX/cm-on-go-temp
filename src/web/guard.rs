// Guard for web UI requests: checks the Host header, the Origin header, and the session token.
//
// - Host must be this server's loopback address (no other name). This defeats DNS rebinding:
//   a malicious site whose name points to 127.0.0.1 still sends `Host: malicious-site`.
// - Origin (when present) must come from the same address, so a page on another site cannot
//   make our browser call the API (CSRF).
// - A random 256-bit token is known only to the page opened by `cm ui`; every API call must
//   carry it in the `X-CM-Token` header.

use rand::rngs::OsRng;
use rand::RngCore;

pub const TOKEN_HEADER: &str = "X-CM-Token";

const TOKEN_BYTES: usize = 32;

/// Why a request was rejected.
#[derive(Debug, PartialEq, Eq)]
pub enum Denied {
    Host,
    Origin,
    Token,
}

pub struct Guard {
    port: u16,
    token: String,
}

impl Guard {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            token: new_token(),
        }
    }

    /// The address opened in the browser. The token is in the `#...` part, which the browser
    /// never sends to the server, which stays out of the Referer header, and which the page
    /// removes from the address bar.
    pub fn start_url(&self) -> String {
        format!("http://127.0.0.1:{}/#{}", self.port, self.token)
    }

    /// Applies to all requests, including static pages.
    pub fn check_origin(&self, host: Option<&str>, origin: Option<&str>) -> Result<(), Denied> {
        let host = host.filter(|h| self.is_own_host(h)).ok_or(Denied::Host)?;
        match origin {
            Some(o) if o != format!("http://{host}") => Err(Denied::Origin),
            _ => Ok(()),
        }
    }

    /// Applies to all API calls.
    pub fn check_token(&self, token: Option<&str>) -> Result<(), Denied> {
        match token {
            Some(t) if same_secret(t, &self.token) => Ok(()),
            _ => Err(Denied::Token),
        }
    }

    fn is_own_host(&self, host: &str) -> bool {
        [("127.0.0.1", self.port), ("localhost", self.port)]
            .iter()
            .any(|(name, port)| host.eq_ignore_ascii_case(&format!("{name}:{port}")))
    }
}

fn new_token() -> String {
    let mut bytes = [0u8; TOKEN_BYTES];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A comparison whose time does not depend on the position of the first differing byte.
fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

#[cfg(test)]
mod tests;
