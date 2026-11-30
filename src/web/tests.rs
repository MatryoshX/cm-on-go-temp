use super::*;

#[test]
fn semua_header_tetap_valid() {
    for (name, value) in SECURITY_HEADERS {
        header(name, value);
    }
    header("Content-Type", JSON);
    for (_, content_type, _) in ASSETS {
        header("Content-Type", content_type);
    }
}

#[test]
fn aset_tidak_memuat_sumber_eksternal() {
    for (path, _, body) in ASSETS {
        for terlarang in [
            "http://",
            "https://",
            "//cdn",
            "@import",
            "<link rel=\"preload\"",
        ] {
            assert!(!body.contains(terlarang), "{path} memuat {terlarang}");
        }
    }
}

#[test]
fn halaman_tidak_memakai_skrip_atau_gaya_sebaris() {
    // CSP melarangnya; tes ini menangkap kesalahan lebih awal.
    let html = ASSETS[0].2;
    assert!(!html.contains("style=") && !html.contains(" onclick="));
    assert_eq!(html.matches("<script").count(), 1);
    assert!(html.contains("<script src=\"/app.js\""));
}

#[test]
fn aset_tidak_memakai_innerhtml() {
    // Isi entri (catatan, URL, nama) tidak dipercaya; hanya textContent yang dipakai.
    assert!(!ASSETS[1].2.contains("innerHTML"));
}

#[test]
fn kolom_rahasia_di_markup_bukan_type_password() {
    // Browser menawarkan menyimpan password hanya dari kolom type="password"; app.js
    // mengembalikannya ke type="password" bila browser tidak bisa menyamarkan lewat CSS.
    let html = ASSETS[0].2;
    assert!(!html.contains("type=\"password\""));
    assert!(html.matches("class=\"secret\"").count() >= 5);
    assert!(ASSETS[2].2.contains("-webkit-text-security"));
}
