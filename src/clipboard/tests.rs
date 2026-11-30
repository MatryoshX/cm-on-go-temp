use super::test_support::Fake;
use super::*;

fn setup() -> (Clipboard, Fake, Instant) {
    let fake = Fake::default();
    let clipboard = Clipboard::with_board(Box::new(fake.clone()), Duration::from_secs(20));
    (clipboard, fake, Instant::now())
}

#[test]
fn salinan_dibersihkan_setelah_waktunya() {
    let (mut clipboard, fake, start) = setup();
    clipboard.copy("rahasia", start).unwrap();
    assert_eq!(fake.0.borrow().as_deref(), Some("rahasia"));
    assert_eq!(clipboard.due(), Some(start + Duration::from_secs(20)));

    // Belum waktunya: tidak ada yang berubah.
    let early = start + Duration::from_secs(19);
    assert_eq!(clipboard.clear_if_due(early), Ok(false));
    assert_eq!(fake.0.borrow().as_deref(), Some("rahasia"));

    let on_time = start + Duration::from_secs(20);
    assert_eq!(clipboard.clear_if_due(on_time), Ok(true));
    assert_eq!(*fake.0.borrow(), None);
    assert_eq!(clipboard.due(), None);
}

#[test]
fn isi_yang_sudah_diganti_pengguna_tidak_disentuh() {
    let (mut clipboard, fake, start) = setup();
    clipboard.copy("rahasia", start).unwrap();
    *fake.0.borrow_mut() = Some("hal lain".to_string());

    assert_eq!(clipboard.clear_now(), Ok(false));
    assert_eq!(fake.0.borrow().as_deref(), Some("hal lain"));
    assert_eq!(clipboard.due(), None);
}

#[test]
fn salinan_baru_menggantikan_jadwal_lama() {
    let (mut clipboard, fake, start) = setup();
    clipboard.copy("satu", start).unwrap();
    let later = start + Duration::from_secs(10);
    clipboard.copy("dua", later).unwrap();

    assert_eq!(clipboard.due(), Some(later + Duration::from_secs(20)));
    assert_eq!(clipboard.clear_now(), Ok(true));
    assert_eq!(*fake.0.borrow(), None);
}

#[test]
fn tanpa_salinan_tidak_ada_yang_dibersihkan() {
    let (mut clipboard, fake, _) = setup();
    *fake.0.borrow_mut() = Some("milik pengguna".to_string());
    assert_eq!(clipboard.clear_now(), Ok(false));
    assert_eq!(fake.0.borrow().as_deref(), Some("milik pengguna"));
}
