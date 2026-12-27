// Entries of the open vault: reading, changing (saved at once), and copying their secrets.

use super::{AppError, Session};
use crate::clock;
use crate::qr;
use crate::vault::{self, Changes, Entry, VaultData, VaultError};
use std::time::Instant;
use zeroize::Zeroizing;

/// Which secret of an entry is meant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Secret {
    #[default]
    Password,
    Pin,
    Key,
}

/// A new entry. It needs at least one of password, PIN, and secret key.
#[derive(Default)]
pub struct NewEntry {
    pub name: String,
    pub service: String,
    pub username: String,
    pub email: String,
    pub url: String,
    pub notes: String,
    pub password: Zeroizing<String>,
    pub pin: Zeroizing<String>,
    pub secret_key: Zeroizing<String>,
    pub icon: String,
}

/// What a form says about one secret: an empty `value` keeps the stored one, `clear` removes it.
#[derive(Default)]
pub struct SecretEdit {
    pub value: Zeroizing<String>,
    pub clear: bool,
}

impl SecretEdit {
    /// The form `VaultData::update` takes: `None` keeps, an empty value removes.
    fn into_change(self) -> Result<Option<Zeroizing<String>>, VaultError> {
        match (self.value.is_empty(), self.clear) {
            (false, true) => Err(VaultError::InvalidEntry(
                "give a new value or ask to remove it, not both",
            )),
            (false, false) => Ok(Some(self.value)),
            (true, true) => Ok(Some(Zeroizing::default())),
            (true, false) => Ok(None),
        }
    }
}

/// Changes to one entry; `None` leaves that field as it is.
#[derive(Default)]
pub struct EntryEdit {
    pub rename: Option<String>,
    pub service: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub url: Option<String>,
    pub notes: Option<String>,
    pub password: SecretEdit,
    pub pin: SecretEdit,
    pub secret_key: SecretEdit,
    pub icon: Option<String>,
}

impl Session {
    pub fn entries(&self, query: &str) -> Result<Vec<&Entry>, AppError> {
        Ok(self.open()?.data.search(query))
    }

    pub fn entry(&self, name: &str) -> Result<&Entry, AppError> {
        let data = &self.open()?.data;
        Ok(&data.entries[data.position(name)?])
    }

    /// One secret of an entry, only on explicit request. Empty if the entry has none.
    pub fn secret(&self, name: &str, which: Secret) -> Result<&str, AppError> {
        let entry = self.entry(name)?;
        Ok(match which {
            Secret::Password => &entry.password,
            Secret::Pin => &entry.pin,
            Secret::Key => &entry.secret_key,
        })
    }

    /// The QR code of an entry's password: its width and one character per module.
    pub fn password_qr(&self, name: &str) -> Result<(usize, String), AppError> {
        qr::modules(self.secret(name, Secret::Password)?).map_err(AppError::invalid)
    }

    /// Adds an entry and returns the name it was stored under.
    pub fn add(&mut self, new: NewEntry) -> Result<String, AppError> {
        let name = new.name.trim().to_string();
        let mut entry = Entry::new(
            name.clone(),
            &new.service,
            new.username,
            new.password,
            new.url,
            new.notes,
            clock::now_unix(),
        );
        entry.email = new.email.trim().to_string();
        entry.set_pin(new.pin);
        entry.set_secret_key(&new.secret_key);
        entry.icon = new.icon;
        self.modify(|data| data.add(entry))?;
        Ok(name)
    }

    /// Changes an entry and returns its (possibly new) name.
    pub fn edit(&mut self, name: &str, edit: EntryEdit) -> Result<String, AppError> {
        self.modify(|data| {
            let changes = Changes {
                rename: edit.rename,
                service: edit.service,
                username: edit.username,
                email: edit.email,
                url: edit.url,
                notes: edit.notes,
                password: edit.password.into_change()?,
                pin: edit.pin.into_change()?,
                secret_key: edit.secret_key.into_change()?,
                icon: edit.icon,
            };
            let entry = data.update(name, changes, clock::now_unix())?;
            Ok(entry.name.clone())
        })
    }

    pub fn delete(&mut self, name: &str) -> Result<(), AppError> {
        self.modify(|data| data.remove(name).map(drop))
    }

    /// Copies a stored secret to this computer's clipboard, where it is kept out of the history
    /// and cloud clipboard and cleared automatically.
    pub fn copy_secret(&mut self, name: &str, which: Secret) -> Result<(), AppError> {
        let secret = Zeroizing::new(self.secret(name, which)?.to_string());
        if secret.is_empty() {
            return Err(AppError::invalid(
                "this entry has nothing of that kind to copy",
            ));
        }
        self.put_on_clipboard(&secret)
    }

    /// Like `copy_secret`, for text that is not stored (a generator result).
    pub fn copy_text(&mut self, text: &str) -> Result<(), AppError> {
        self.open()?;
        self.put_on_clipboard(text)
    }

    fn put_on_clipboard(&mut self, text: &str) -> Result<(), AppError> {
        self.clipboard
            .copy(text, Instant::now())
            .map_err(AppError::failed)
    }

    /// Applies `change` to the open vault and then saves it to disk.
    fn modify<T>(
        &mut self,
        change: impl FnOnce(&mut VaultData) -> Result<T, VaultError>,
    ) -> Result<T, AppError> {
        let vault = self.unlocked.as_mut().ok_or_else(AppError::locked)?;
        let result = change(&mut vault.data)?;
        let written = vault::save(&self.path, vault);
        self.finish_write(written)?;
        Ok(result)
    }
}
