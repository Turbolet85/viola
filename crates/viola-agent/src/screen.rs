//! The pre-send readiness gate's screen model as the contract sees it: the child's output fed in,
//! and a closed verdict read out. The adapter builds the model and binds its own signatures.

use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    Ready,
    InputNotReady,
}

impl Readiness {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::InputNotReady => "input-not-ready",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateStep {
    Wait,
    Done(Readiness),
}

/// The screen as fed so far. Once poisoned it drops every byte unread until the next resize.
pub trait ScreenModel {
    fn feed(&mut self, bytes: &[u8], now: Instant);

    fn resize(&mut self, rows: u16, cols: u16, now: Instant);

    fn poison(&mut self);

    fn is_poisoned(&self) -> bool;

    /// `(rows, cols)` as last built.
    fn size(&self) -> (u16, u16);

    /// Every row's text, top to bottom; `None` once poisoned.
    fn rows(&self) -> Option<Vec<String>>;

    /// The gate's step at `now` for a send waiting since `waiting_since`.
    fn verdict(&self, waiting_since: Instant, now: Instant) -> GateStep;
}
