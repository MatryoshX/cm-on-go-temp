// A credential entry inside the vault, plus searching and name checks.

use super::{VaultData, VaultError};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

const MAX_NAME_CHARS: usize = 100;
const MAX_SERVICE_CHARS: usize = 100;

/// One credential. Times are seconds since 1970 (UTC), see the `clock` module.
/// Only the password is overwritten with zeros when an entry is dropped; the other fields are
/// not the main secret (the whole vault stays encrypted on disk anyway).
#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    /// The service this entry belongs to (for example "GitHub"); empty when not set. Entries
    /// of one service are listed together. Vaults saved before CP11 have no such field.
    #[serde(default)]
    pub service: String,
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
            password: take_secret(password),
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
    }
}

/// Moves the contents of a `String` out of `Zeroizing` without making a new copy in memory.
fn take_secret(mut secret: Zeroizing<String>) -> String {
    std::mem::take(&mut *secret)
}

/// Result of `VaultData::merge`: how many entries were added, replaced, and skipped.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MergeReport {
    pub added: usize,
    pub replaced: usize,
    pub skipped: usize,
}

/// Changes to one entry; `None` fields are left as they were.
#[derive(Default)]
pub struct Changes {
    pub rename: Option<String>,
    pub service: Option<String>,
    pub username: Option<String>,
    pub url: Option<String>,
    pub notes: Option<String>,
    pub password: Option<Zeroizing<String>>,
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

    /// Entries whose name, service, username, URL, or notes contain `query` (passwords are not
    /// searched), with the entries of one service together (see `Entry::sort_key`). An empty
    /// `query` means all entries.
    pub fn search(&self, query: &str) -> Vec<&Entry> {
        let query = query.to_lowercase();
        let mut found: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| {
                [&e.name, &e.service, &e.username, &e.url, &e.notes]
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

    /// Adds a new entry; its name and service are checked like `check_name` and `check_service`.
    pub fn add(&mut self, entry: Entry) -> Result<(), VaultError> {
        self.check_name(&entry.name, None)?;
        Self::check_service(&entry.service)?;
        self.entries.push(entry);
        Ok(())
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
        let entry = &mut self.entries[index];
        if let Some(new_name) = changes.rename {
            entry.name = new_name.trim().to_string();
        }
        if let Some(service) = changes.service {
            entry.service = service.trim().to_string();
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

    /// Merges `incoming` into this vault. Names that already exist are skipped, or replaced by
    /// the incoming entry when `replace` is set. Entries that are not taken are overwritten with
    /// zeros when dropped.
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

    /// Removes the entry called `name`; its password is overwritten with zeros when dropped.
    pub fn remove(&mut self, name: &str) -> Result<Entry, VaultError> {
        Ok(self.entries.remove(self.position(name)?))
    }
}

fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

#[cfg(test)]
mod tests;
