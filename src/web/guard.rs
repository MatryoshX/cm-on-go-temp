// Penjaga permintaan UI web: memeriksa header Host, Origin, dan token sesi.
//
// - Host harus alamat loopback server ini (bukan nama lain). Ini menggagalkan DNS rebinding:
//   situs jahat yang namanya diarahkan ke 127.0.0.1 tetap mengirim `Host: situs-jahat`.
// - Origin (bila ada) harus berasal dari alamat yang sama, supaya halaman di situs lain tidak
//   bisa menyuruh browser kita memanggil API (CSRF).
// - Token acak 256 bit hanya diketahui halaman yang dibuka oleh `cm ui`; semua panggilan API
//   wajib membawanya di header `X-CM-Token`.

use rand::rngs::OsRng;
use rand::RngCore;

pub const TOKEN_HEADER: &str = "X-CM-Token";

const TOKEN_BYTES: usize = 32;

/// Alasan sebuah permintaan ditolak.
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

    /// Alamat yang dibuka di browser. Token ada di bagian `#...`, yang tidak pernah dikirim
    /// browser ke server, tidak masuk header Referer, dan dihapus dari bilah alamat oleh halaman.
    pub fn start_url(&self) -> String {
        format!("http://127.0.0.1:{}/#{}", self.port, self.token)
    }

    /// Berlaku untuk semua permintaan, termasuk halaman statis.
    pub fn check_origin(&self, host: Option<&str>, origin: Option<&str>) -> Result<(), Denied> {
        let host = host.filter(|h| self.is_own_host(h)).ok_or(Denied::Host)?;
        match origin {
            Some(o) if o != format!("http://{host}") => Err(Denied::Origin),
            _ => Ok(()),
        }
    }

    /// Berlaku untuk semua panggilan API.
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

/// Perbandingan yang waktunya tidak bergantung pada posisi byte pertama yang berbeda.
fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

#[cfg(test)]
mod tests;
