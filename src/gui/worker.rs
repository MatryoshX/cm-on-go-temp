// Opening a vault takes about a second (Argon2id) and writing to a flash drive can take longer,
// so those calls run on their own thread. The session moves there and comes back with the
// result; meanwhile the window has no session and therefore cannot start a second call.

use crate::app::{AppError, Restored, Session};
use crate::install::Installed;
use eframe::egui;
use std::sync::mpsc::{self, Receiver};
use std::thread;

/// The result of a finished call.
pub enum Done {
    /// The number of entries of the vault that was opened or created.
    Opened(Result<usize, AppError>),
    Restored(Result<Restored, AppError>),
    Installed(Result<Installed, AppError>),
    /// The names of the old copies that still open with the previous password.
    PasswordChanged(Result<Vec<String>, AppError>),
}

pub struct Worker {
    session: Option<Session>,
    running: Option<Receiver<(Session, Done)>>,
}

impl Worker {
    pub fn new(session: Session) -> Self {
        Self {
            session: Some(session),
            running: None,
        }
    }

    /// `None` while a call is running.
    pub fn session(&mut self) -> Option<&mut Session> {
        self.session.as_mut()
    }

    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    /// Runs `job` off the window's thread and wakes the window when it is done. Ignored while
    /// another call is running.
    pub fn start(
        &mut self,
        ctx: &egui::Context,
        job: impl FnOnce(&mut Session) -> Done + Send + 'static,
    ) {
        let Some(mut session) = self.session.take() else {
            return;
        };
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let done = job(&mut session);
            // Fails only if the window is already gone; the session is then dropped (locked).
            let _ = sender.send((session, done));
            ctx.request_repaint();
        });
        self.running = Some(receiver);
    }

    /// The result of the running call, once, when it has finished.
    pub fn poll(&mut self) -> Option<Done> {
        let (session, done) = self.running.as_ref()?.try_recv().ok()?;
        self.session = Some(session);
        self.running = None;
        Some(done)
    }
}
