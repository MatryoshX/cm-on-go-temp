use super::*;

#[test]
fn tanggal_dari_detik() {
    assert_eq!(format_utc(0), "1970-01-01 00:00 UTC");
    assert_eq!(format_utc(1_700_000_000), "2023-11-14 22:13 UTC");
    // Hari kabisat 29 Februari 2024.
    assert_eq!(format_utc(1_709_164_800), "2024-02-29 00:00 UTC");
}
