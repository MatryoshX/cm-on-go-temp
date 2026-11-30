// Entri credential di dalam vault, beserta pencarian dan pemeriksaan nama.

use super::{VaultData, VaultError};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

const MAX_NAME_CHARS: usize = 100;

/// Satu credential. Waktu dalam detik sejak 1970 (UTC), lihat modul `clock`.
/// Hanya password yang ditimpa nol saat entri dibuang; field lain bukan rahasia utama
/// (seluruh isi vault tetap terenkripsi di disk).
#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub notes: String,
    pub created_at: u64,
    pub updated_at: u64,
}

impl Entry {
    pub fn new(
        name: String,
        username: String,
        password: Zeroizing<String>,
        url: String,
        notes: String,
        now: u64,
    ) -> Self {
        Self {
            name,
            username,
            password: take_secret(password),
            url,
            notes,
            created_at: now,
            updated_at: now,
        }
    }

    /// Mengganti password; yang lama ditimpa nol lebih dulu.
    pub fn set_password(&mut self, password: Zeroizing<String>) {
        self.password.zeroize();
        self.password = take_secret(password);
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.password.zeroize();
    }
}

/// Memindahkan isi `String` keluar dari `Zeroizing` tanpa membuat salinan baru di memori.
fn take_secret(mut secret: Zeroizing<String>) -> String {
    std::mem::take(&mut *secret)
}

/// Hasil `VaultData::merge`: jumlah entri yang ditambah, diganti, dan dilewati.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MergeReport {
    pub added: usize,
    pub replaced: usize,
    pub skipped: usize,
}

/// Perubahan pada satu entri; bidang `None` dibiarkan seperti semula.
#[derive(Default)]
pub struct Changes {
    pub rename: Option<String>,
    pub username: Option<String>,
    pub url: Option<String>,
    pub notes: Option<String>,
    pub password: Option<Zeroizing<String>>,
}

impl VaultData {
    /// Posisi entri bernama `name`; huruf besar/kecil diabaikan.
    pub fn position(&self, name: &str) -> Result<usize, VaultError> {
        self.entries
            .iter()
            .position(|e| same_name(&e.name, name))
            .ok_or_else(|| VaultError::EntryNotFound(name.to_string()))
    }

    /// Memeriksa nama baru: tidak kosong, tidak terlalu panjang, dan belum dipakai entri lain.
    /// `except` adalah posisi entri yang sedang diubah, supaya boleh tetap memakai namanya sendiri.
    pub fn check_name(&self, name: &str, except: Option<usize>) -> Result<(), VaultError> {
        if name.is_empty() {
            return Err(VaultError::InvalidEntry("nama tidak boleh kosong"));
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(VaultError::InvalidEntry(
                "nama terlalu panjang (maksimal 100 karakter)",
            ));
        }
        let taken = self
            .entries
            .iter()
            .enumerate()
            .any(|(i, e)| Some(i) != except && same_name(&e.name, name));
        if taken {
            return Err(VaultError::EntryExists(name.to_string()));
        }
        Ok(())
    }

    /// Entri yang namanya, username, URL, atau catatannya memuat `query` (password tidak dicari),
    /// diurutkan menurut nama. `query` kosong berarti semua entri.
    pub fn search(&self, query: &str) -> Vec<&Entry> {
        let query = query.to_lowercase();
        let mut found: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| {
                [&e.name, &e.username, &e.url, &e.notes]
                    .into_iter()
                    .any(|field| field.to_lowercase().contains(&query))
            })
            .collect();
        found.sort_by_key(|e| e.name.to_lowercase());
        found
    }

    /// Menambah entri baru; namanya diperiksa seperti `check_name`.
    pub fn add(&mut self, entry: Entry) -> Result<(), VaultError> {
        self.check_name(&entry.name, None)?;
        self.entries.push(entry);
        Ok(())
    }

    /// Menerapkan `changes` pada entri bernama `name`. Semua pemeriksaan selesai sebelum ada
    /// yang diubah, jadi bila gagal entri tetap utuh.
    pub fn update(&mut self, name: &str, changes: Changes, now: u64) -> Result<&Entry, VaultError> {
        let index = self.position(name)?;
        if let Some(new_name) = &changes.rename {
            self.check_name(new_name.trim(), Some(index))?;
        }
        let entry = &mut self.entries[index];
        if let Some(new_name) = changes.rename {
            entry.name = new_name.trim().to_string();
        }
        if let Some(username) = changes.username {
            entry.username = username;
        }
        if let Some(url) = changes.url {
            entry.url = url;
        }
        if let Some(notes) = changes.notes {
            entry.notes = notes;
        }
        if let Some(password) = changes.password {
            entry.set_password(password);
        }
        entry.updated_at = now;
        Ok(entry)
    }

    /// Menggabungkan `incoming` ke vault ini. Nama yang sudah ada dilewati, atau digantikan oleh
    /// entri masuk bila `replace`. Entri yang tidak masuk ditimpa nol saat dibuang.
    pub fn merge(&mut self, incoming: Vec<Entry>, replace: bool) -> MergeReport {
        let mut report = MergeReport::default();
        for entry in incoming {
            match self.position(&entry.name) {
                Err(_) => {
                    self.entries.push(entry);
                    report.added += 1;
                }
                Ok(index) if replace => {
                    self.entries[index] = entry;
                    report.replaced += 1;
                }
                Ok(_) => report.skipped += 1,
            }
        }
        report
    }

    /// Menghapus entri bernama `name`; password-nya ditimpa nol saat entri dibuang.
    pub fn remove(&mut self, name: &str) -> Result<Entry, VaultError> {
        Ok(self.entries.remove(self.position(name)?))
    }
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

#[cfg(test)]
mod tests;
