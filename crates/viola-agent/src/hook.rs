//! The hook side of the contract: an agent's hook named by its word and tier, a spine or activity
//! payload mapped to its normalised event, and a dialog-tier payload classified into a dialog.

use serde_json::Value;
use veil::Redact;
use viola_core::EventKind;

use crate::DialogKind;

/// What a hook is to viola: an event on the ordering spine, an activity event, the session's end,
/// or one of the two dialog tiers, answered by a decision body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookTier {
    Spine,
    Activity,
    SessionEnd,
    /// A tool call announced before it runs.
    ToolGate,
    /// A permission the agent asks for.
    PermissionAsk,
}

impl HookTier {
    pub const fn is_dialog(self) -> bool {
        matches!(self, Self::ToolGate | Self::PermissionAsk)
    }
}

/// One hook the adapter registers: its kebab-case word and its tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hook {
    word: &'static str,
    tier: HookTier,
}

impl Hook {
    pub const fn new(word: &'static str, tier: HookTier) -> Self {
        Self { word, tier }
    }

    /// The kebab-case word, equal to diag-line `$defs.hook_event`.
    pub const fn as_str(self) -> &'static str {
        self.word
    }

    pub const fn tier(self) -> HookTier {
        self.tier
    }

    pub const fn is_dialog(self) -> bool {
        self.tier.is_dialog()
    }
}

/// A hook payload mapped to its event: the kind, its `data`, and one drift entry per known field
/// that arrived with the wrong type (read as absent). `data` is content: its `Debug` is redacted.
#[derive(Clone, PartialEq, Redact)]
pub struct Normalised {
    pub kind: EventKind,
    #[redact]
    pub data: Value,
    pub drift: Vec<Value>,
    /// A session start's own transcript path, only when it passes the adapter's transcript shape
    /// check against its own session id; never in `data`.
    #[redact]
    pub transcript: Option<String>,
    /// A failed turn whose error word is outside the agent's declared words: noticed by this mark
    /// alone, never by its text.
    pub unknown_value: bool,
}

/// A tool whose dialog the agent raises: its name and the dialog kind it raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogTool {
    pub name: &'static str,
    pub kind: DialogKind,
}

/// A dialog-tier payload, classified: the hook that raised it, its kind and `data` (the dialog
/// event's, without `dialog_id`), the tool, the tool's input, and whether it repeats an earlier
/// tool gate's dialog. `data` and `input` are content: their `Debug` is redacted.
#[derive(Clone, PartialEq, Redact)]
pub struct Dialog {
    pub hook: Hook,
    pub kind: DialogKind,
    #[redact]
    pub data: Value,
    pub tool: Option<DialogTool>,
    #[redact]
    pub input: Value,
    pub continuation: bool,
}
