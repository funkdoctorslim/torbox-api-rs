use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// A base64-encoded file attached to an assistant message.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatFile {
    pub name: String,
    pub data: String,
}

impl fmt::Debug for ChatFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChatFile")
            .field("name", &self.name)
            .field("data", &format!("[REDACTED {} bytes]", self.data.len()))
            .finish()
    }
}

impl ChatFile {
    /// Create a file attachment from already base64-encoded data.
    pub fn new(name: impl Into<String>, base64_data: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data: base64_data.into(),
        }
    }

    /// Create a file attachment from raw bytes, base64-encoding them.
    pub fn from_bytes(name: impl Into<String>, bytes: &[u8]) -> Self {
        use base64::Engine as _;
        Self {
            name: name.into(),
            data: base64::engine::general_purpose::STANDARD.encode(bytes),
        }
    }
}

/// Request body for `POST /v1/api/assistant/chat`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<ChatFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<String>,
}

impl ChatRequest {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }

    /// Resume an existing conversation.
    pub fn session_id(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }

    pub fn file(mut self, file: ChatFile) -> Self {
        self.files.push(file);
        self
    }

    /// Declare an extra capability supported by the calling chat interface.
    pub fn block(mut self, block: impl Into<String>) -> Self {
        self.blocks.push(block.into());
        self
    }
}

/// Daily assistant usage (`GET /v1/api/assistant/usage`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssistantUsage {
    /// Share of the day's allowance that has been used (0..=1).
    #[serde(default)]
    pub used: f64,
    pub resets_at: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Support hand-off metadata on an assistant conversation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssistantSupport {
    pub id: Option<String>,
    pub state: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// A conversation summary (`GET /v1/api/assistant/conversations`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssistantConversationSummary {
    pub id: String,
    pub title: Option<String>,
    pub created_at: Option<f64>,
    pub updated_at: Option<f64>,
    pub messages: Option<u64>,
    pub support: Option<AssistantSupport>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// A single message in an assistant conversation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssistantMessage {
    pub id: Option<String>,
    pub role: Option<String>,
    pub text: String,
    pub at: Option<f64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// A full assistant conversation (`GET /v1/api/assistant/conversations/{id}`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssistantConversation {
    pub id: String,
    pub title: Option<String>,
    pub created_at: Option<f64>,
    pub updated_at: Option<f64>,
    pub revision: Option<u64>,
    #[serde(default)]
    pub messages: Vec<AssistantMessage>,
    pub support: Option<serde_json::Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// An event emitted while the assistant streams a response.
#[derive(Debug, Clone, PartialEq)]
pub enum AssistantEvent {
    /// The assistant called one of its TorBox tools.
    Tool {
        name: String,
        extra: BTreeMap<String, serde_json::Value>,
    },
    /// A piece of the assistant's markdown answer.
    Text { text: String },
    /// The chat was handed to the support team.
    Support {
        id: String,
        extra: BTreeMap<String, serde_json::Value>,
    },
    /// The share of the day's allowance used by this conversation.
    Usage {
        used: f64,
        resets_at: Option<String>,
        extra: BTreeMap<String, serde_json::Value>,
    },
    /// The assistant failed to answer.
    Error {
        error: Option<String>,
        detail: Option<String>,
        data: serde_json::Value,
    },
    /// The answer finished.
    Done,
    /// An event this SDK version does not model yet.
    Unknown { event: String, data: String },
}
