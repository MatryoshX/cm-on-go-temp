// A credential entry inside the vault, plus searching and name checks.

use super::{VaultData, VaultError};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

const MAX_NAME_CHARS: usize = 100;
const MAX_SERVICE_CHARS: usize = 100;
const MAX_EMAIL_CHARS: usize = 254;
const MAX_PIN_CHARS: usize = 64;
const MAX_SECRET_KEY_CHARS: usize = 256;
const MAX_ICON_CHARS: usize = 40;

/// One credential. Times are seconds since 1970 (UTC), see the `clock` module.
/// The password, the PIN, and the secret key are overwritten with zeros when an entry is dropped; the
/// other fields are not the main secret (the whole vault stays encrypted on disk anyway).
#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    /// The service this entry belongs to (for example "GitHub"); empty when not set. Entries
    /// of one service are listed together. Vaults saved before CP11 have no such field.
    #[serde(default)]
    pub service: String,
    pub username: String,
    /// Empty when not set. Vaults saved before format version 4 have no such field.
    #[serde(default)]
    pub email: String,
    pub password: String,
    /// A PIN, kept apart from the password so that an entry can have both; empty when there is
    /// none. Vaults saved before format version 4 have no such field.
    #[serde(default)]
    pub pin: String,
    /// A key that a service made for the user (for example the 64-character backup key of a
    /// messaging app); empty when there is none. An entry has at least one of password, PIN, and
    /// secret key.
    /// Vaults saved before format version 3 have no such field.
    #[serde(default)]
    pub secret_key: String,
    /// Which icon to show for the entry (a name such as "github"); empty means "choose from the
    /// service, name, and URL". Vaults saved before format version 3 have no such field.
    #[serde(default)]
    pub icon: String,
    pub url: String,
    pub notes: String,
    pub created_at: u64,
    pub updated_at: u64,
}

impl Entry {
    pub fn new(
        name: String,
        service: &str,
        username: String,
        password: Zeroizing<String>,
        url: String,
        notes: String,
        now: u64,
    ) -> Self {
        Self {
            name,
            service: service.trim().to_string(),
            username,
            email: String::new(),
            password: take_secret(password),
            pin: String::new(),
            secret_key: String::new(),
            icon: String::new(),
            url,
            notes,
            created_at: now,
            updated_at: now,
        }
    }

    /// Replaces the password; the old one is overwritten with zeros first.
    pub fn set_password(&mut self, password: Zeroizing<String>) {
        self.password.zeroize();
        self.password = take_secret(password);
    }

    /// Replaces the PIN; the old one is overwritten with zeros first. An empty one removes it.
    pub fn set_pin(&mut self, pin: Zeroizing<String>) {
        self.pin.zeroize();
        self.pin = take_secret(pin);
    }

    /// Replaces the secret key with `key` after cleaning it (see `clean_secret_key`); the old one
    /// is overwritten with zeros first. An empty `key` removes it.
    pub fn set_secret_key(&mut self, key: &str) {
        self.secret_key.zeroize();
        self.secret_key = take_secret(clean_secret_key(key));
    }

    /// Entries of one service sort together, under the service's name; an entry without a
    /// service sorts under its own name. Within a service, entries sort by name.
    fn sort_key(&self) -> (String, String) {
        let group = if self.service.is_empty() {
            &self.name
        } else {
            &self.service
        };
        (group.to_lowercase(), self.name.to_lowercase())
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        self.password.zeroize();
        self.pin.zeroize();
        self.secret_key.zeroize();
    }
}

/// A secret key as it is stored: spaces, tabs, line breaks, and hyphens are dropped, so a key
/// pasted in groups ("ab12 cd34" or "ab12-cd34") is saved as one run of characters.
pub fn clean_secret_key(raw: &str) -> Zeroizing<String> {
    Zeroizing::new(
        raw.chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect(),
    )
}

/// Moves the contents of a `String` out of `Zeroizing` without making a new copy in memory.
fn take_secret(mut secret: Zeroizing<String>) -> String {
    std::mem::take(&mut *secret)
}

/// Changes to one entry; `None` fields are left as they were.
#[derive(Default)]
pub struct Changes {
    pub rename: Option<String>,
    pub service: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub url: Option<String>,
    pub notes: Option<String>,
    /// An empty password or PIN removes it.
    pub password: Option<Zeroizing<String>>,
    pub pin: Option<Zeroizing<String>>,
    /// The new secret key as typed (it is cleaned when applied); an empty one removes the key.
    pub secret_key: Option<Zeroizing<String>>,
    /// The new icon name; an empty one means "choose automatically".
    pub icon: Option<String>,
}

impl VaultData {
    /// The position of the entry called `name`; letter case is ignored.
    pub fn position(&self, name: &str) -> Result<usize, VaultError> {
        self.entries
            .iter()
            .position(|e| same_name(&e.name, name))
            .ok_or_else(|| VaultError::EntryNotFound(name.to_string()))
    }

    /// Checks a new name: not empty, not too long, and not used by another entry.
    /// `except` is the position of the entry being edited, so it may keep its own name.
    pub fn check_name(&self, name: &str, except: Option<usize>) -> Result<(), VaultError> {
        if name.is_empty() {
            return Err(VaultError::InvalidEntry("name must not be empty"));
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(VaultError::InvalidEntry(
                "name is too long (at most 100 characters)",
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

    /// Checks a service name: not too long (an empty one means "no service").
    pub fn check_service(service: &str) -> Result<(), VaultError> {
        if service.trim().chars().count() > MAX_SERVICE_CHARS {
            return Err(VaultError::InvalidEntry(
                "service is too long (at most 100 characters)",
            ));
        }
        Ok(())
    }

    /// Checks an email address: only its length (an empty one means "not set").
    pub fn check_email(email: &str) -> Result<(), VaultError> {
        if email.chars().count() > MAX_EMAIL_CHARS {
            return Err(VaultError::InvalidEntry(
                "email is too long (at most 254 characters)",
            ));
        }
        Ok(())
    }

    /// Checks a PIN: not too long and without control characters (an empty one means "no PIN").
    pub fn check_pin(pin: &str) -> Result<(), VaultError> {
        if pin.chars().count() > MAX_PIN_CHARS {
            return Err(VaultError::InvalidEntry(
                "PIN is too long (at most 64 characters)",
            ));
        }
        if pin.chars().any(char::is_control) {
            return Err(VaultError::InvalidEntry(
                "PIN must not contain control characters",
            ));
        }
        Ok(())
    }

    /// Checks a cleaned secret key: not too long and without control characters (an empty one
    /// means "no key").
    pub fn check_secret_key(key: &str) -> Result<(), VaultError> {
        if key.chars().count() > MAX_SECRET_KEY_CHARS {
            return Err(VaultError::InvalidEntry(
                "secret key is too long (at most 256 characters)",
            ));
        }
        if key.chars().any(char::is_control) {
            return Err(VaultError::InvalidEntry(
                "secret key must not contain control characters",
            ));
        }
        Ok(())
    }

    /// Checks an icon name: lower-case letters, digits, and hyphens only (an empty one means
    /// "choose automatically").
    pub fn check_icon(icon: &str) -> Result<(), VaultError> {
        let valid = icon.chars().count() <= MAX_ICON_CHARS
            && icon
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid {
            Ok(())
        } else {
            Err(VaultError::InvalidEntry(
                "icon must be lower-case letters, digits, and hyphens (at most 40 characters)",
            ))
        }
    }

    /// Entries whose name, service, username, email, URL, or notes contain `query`
    /// (passwords, PINs, and secret keys are not searched), with the entries of one service together (see `Entry::sort_key`). An empty
    /// `query` means all entries.
    pub fn search(&self, query: &str) -> Vec<&Entry> {
        let query = query.to_lowercase();
        let mut found: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| {
                [&e.name, &e.service, &e.username, &e.email, &e.url, &e.notes]
                    .into_iter()
                    .any(|field| field.to_lowercase().contains(&query))
            })
            .collect();
        found.sort_by_key(|e| e.sort_key());
        found
    }

    /// The entries of one service (letter case is ignored), in list order.
    pub fn in_service(&self, service: &str) -> Vec<&Entry> {
        let mut found: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| same_name(&e.service, service))
            .collect();
        found.sort_by_key(|e| e.sort_key());
        found
    }

    /// Adds a new entry; its fields are checked like `check_name`, `check_service`,
    /// `check_email`, `check_pin`, `check_secret_key`, and `check_icon`, and it needs a password,
    /// a PIN, or a secret key.
    pub fn add(&mut self, entry: Entry) -> Result<(), VaultError> {
        self.check_name(&entry.name, None)?;
        Self::check_service(&entry.service)?;
        Self::check_email(&entry.email)?;
        Self::check_pin(&entry.pin)?;
        Self::check_secret_key(&entry.secret_key)?;
        Self::check_icon(&entry.icon)?;
        Self::check_has_secret([&entry.password, &entry.pin, &entry.secret_key])?;
        self.entries.push(entry);
        Ok(())
    }

    /// `secrets` are the password, the PIN, and the secret key as they would be stored.
    fn check_has_secret(secrets: [&str; 3]) -> Result<(), VaultError> {
        if secrets.iter().any(|secret| !secret.is_empty()) {
            Ok(())
        } else {
            Err(VaultError::InvalidEntry(
                "an entry needs a password, a PIN, or a secret key",
            ))
        }
    }

    /// Applies `changes` to the entry called `name`. All checks finish before anything is
    /// changed, so on failure the entry stays intact.
    pub fn update(&mut self, name: &str, changes: Changes, now: u64) -> Result<&Entry, VaultError> {
        let index = self.position(name)?;
        if let Some(new_name) = &changes.rename {
            self.check_name(new_name.trim(), Some(index))?;
        }
        if let Some(service) = &changes.service {
            Self::check_service(service)?;
        }
        if let Some(email) = &changes.email {
            Self::check_email(email.trim())?;
        }
        if let Some(pin) = &changes.pin {
            Self::check_pin(pin)?;
        }
        if let Some(icon) = &changes.icon {
            Self::check_icon(icon)?;
        }
        let new_key = changes.secret_key.as_deref().map(|k| clean_secret_key(k));
        if let Some(key) = &new_key {
            Self::check_secret_key(key)?;
        }
        let entry = &mut self.entries[index];
        Self::check_has_secret([
            changes.password.as_deref().unwrap_or(&entry.password),
            changes.pin.as_deref().unwrap_or(&entry.pin),
            new_key.as_deref().unwrap_or(&entry.secret_key),
        ])?;
        if let Some(new_name) = changes.rename {
            entry.name = new_name.trim().to_string();
        }
        if let Some(service) = changes.service {
            entry.service = service.trim().to_string();
        }
        if let Some(username) = changes.username {
            entry.username = username;
        }
        if let Some(email) = changes.email {
            entry.email = email.trim().to_string();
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
        if let Some(pin) = changes.pin {
            entry.set_pin(pin);
        }
        if let Some(key) = new_key {
            entry.set_secret_key(&key);
        }
        if let Some(icon) = changes.icon {
            entry.icon = icon;
        }
        entry.updated_at = now;
        Ok(entry)
    }

    /// Removes the entry called `name`; its secrets are overwritten with zeros
    /// when dropped.
    pub fn remove(&mut self, name: &str) -> Result<Entry, VaultError> {
        Ok(self.entries.remove(self.position(name)?))
    }
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

#[cfg(test)]
mod tests;
