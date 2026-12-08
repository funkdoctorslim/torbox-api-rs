use reqwest::header;
use serde::Deserialize;
use serde_json::Value;

use crate::error::{Result, TorBoxApiError, TorBoxError};
use crate::http::HttpClient;
use crate::models::assistant::{
    AssistantConversation, AssistantConversationSummary, AssistantEvent, AssistantUsage,
    ChatRequest,
};
use crate::models::response::ApiResponse;

/// Namespace for the TorBox AI assistant (`/v1/api/assistant/*`).
pub struct Assistant<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Assistant<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Send a message to the assistant and stream its answer
    /// (`POST /v1/api/assistant/chat`).
    ///
    /// The SDK requests server-sent events, so the returned [`ChatStream`]
    /// yields structured [`AssistantEvent`]s.
    #[tracing::instrument(skip(self, req))]
    pub async fn chat(&self, req: ChatRequest) -> Result<ChatStream> {
        let http_req = self.http.post_sse("assistant/chat")?.json(&req);
        let response = self.http.send_request(http_req).await?;
        let status = response.status();

        if !status.is_success() {
            return Err(chat_error(response).await);
        }

        let session_id = response
            .headers()
            .get("x-session-id")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let sse = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.contains("text/event-stream"));

        Ok(ChatStream {
            response,
            session_id,
            sse,
            buffer: String::new(),
            finished: false,
        })
    }

    /// Retrieve the user's daily assistant usage (`GET /v1/api/assistant/usage`).
    #[tracing::instrument(skip(self))]
    pub async fn usage(&self) -> Result<AssistantUsage> {
        let req = self.http.get("assistant/usage")?;
        self.http.execute_json(req).await
    }

    /// List the user's open conversations (`GET /v1/api/assistant/conversations`).
    #[tracing::instrument(skip(self))]
    pub async fn conversations(&self) -> Result<Vec<AssistantConversationSummary>> {
        let req = self.http.get("assistant/conversations")?;
        self.http.execute_json(req).await
    }

    /// Retrieve one conversation, optionally only revisions since a Unix timestamp
    /// (`GET /v1/api/assistant/conversations/{session_id}`).
    ///
    /// The API returns `null` when nothing changed since `since`.
    #[tracing::instrument(skip(self))]
    pub async fn conversation(
        &self,
        session_id: &str,
        since: Option<i64>,
    ) -> Result<Option<AssistantConversation>> {
        let mut url = self
            .http
            .url(&format!("assistant/conversations/{session_id}"))?;
        if let Some(since) = since {
            url.query_pairs_mut()
                .append_pair("since", &since.to_string());
        }
        let req = self.http.get_url(url);
        self.http.execute_json_optional(req).await
    }

    /// Delete one conversation (`DELETE /v1/api/assistant/conversations/{session_id}`).
    #[tracing::instrument(skip(self))]
    pub async fn delete_conversation(&self, session_id: &str) -> Result<()> {
        let url = self
            .http
            .url(&format!("assistant/conversations/{session_id}"))?;
        let req = self.http.delete_url(url);
        self.http.execute_empty(req).await
    }

    /// Delete every conversation (`DELETE /v1/api/assistant/conversations`).
    #[tracing::instrument(skip(self))]
    pub async fn delete_conversations(&self) -> Result<()> {
        let req = self.http.delete("assistant/conversations")?;
        self.http.execute_empty(req).await
    }
}

/// A streamed assistant answer.
pub struct ChatStream {
    response: reqwest::Response,
    session_id: Option<String>,
    sse: bool,
    buffer: String,
    finished: bool,
}

impl ChatStream {
    /// The conversation ID assigned by the server, from the `X-Session-ID`
    /// response header.
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    /// Await the next event in the answer, or `None` once the stream ends.
    pub async fn next_event(&mut self) -> Result<Option<AssistantEvent>> {
        loop {
            if self.sse
                && let Some(block) = take_event_block(&mut self.buffer)
            {
                if let Some(event) = parse_sse_block(&block) {
                    return Ok(Some(event));
                }
                continue;
            }

            if self.finished {
                return Ok(None);
            }

            match self
                .response
                .chunk()
                .await
                .map_err(TorBoxError::Transport)?
            {
                Some(chunk) => {
                    let text = String::from_utf8_lossy(&chunk).replace("\r\n", "\n");
                    if !self.sse {
                        if text.is_empty() {
                            continue;
                        }
                        return Ok(Some(AssistantEvent::Text { text }));
                    }
                    self.buffer.push_str(&text);
                }
                None => {
                    self.finished = true;
                    if self.sse {
                        let tail = std::mem::take(&mut self.buffer);
                        if !tail.trim().is_empty()
                            && let Some(event) = parse_sse_block(&tail)
                        {
                            return Ok(Some(event));
                        }
                    }
                    return Ok(None);
                }
            }
        }
    }

    /// Read the whole answer, concatenating its text events.
    pub async fn collect_text(&mut self) -> Result<String> {
        let mut out = String::new();
        while let Some(event) = self.next_event().await? {
            if let AssistantEvent::Text { text } = event {
                out.push_str(&text);
            }
        }
        Ok(out)
    }
}

async fn chat_error(response: reqwest::Response) -> TorBoxError {
    let status = response.status();
    let bytes = response.bytes().await.unwrap_or_default();

    if let Ok(envelope) = serde_json::from_slice::<ApiResponse<Value>>(&bytes) {
        return TorBoxError::Api(TorBoxApiError {
            status,
            error: envelope.error,
            detail: envelope.detail,
            data: envelope.data,
        });
    }

    TorBoxError::UnexpectedResponse {
        status,
        message: format!("assistant chat failed with HTTP status {}", status.as_u16()),
        body: if bytes.is_empty() {
            None
        } else {
            Some(String::from_utf8_lossy(&bytes).chars().take(512).collect())
        },
    }
}

fn take_event_block(buffer: &mut String) -> Option<String> {
    let pos = buffer.find("\n\n")?;
    let block = buffer[..pos].to_string();
    buffer.drain(..pos + 2);
    Some(block)
}

fn parse_sse_block(block: &str) -> Option<AssistantEvent> {
    let mut event = "message";
    let mut data_lines = Vec::new();

    for line in block.lines() {
        if let Some(value) = line.strip_prefix("event:") {
            event = value.trim();
        } else if let Some(value) = line.strip_prefix("data:") {
            data_lines.push(value.strip_prefix(' ').unwrap_or(value));
        }
    }

    if data_lines.is_empty() {
        return None;
    }

    Some(parse_event(event, &data_lines.join("\n")))
}

#[derive(Deserialize)]
struct TextData {
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct ToolData {
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct SupportData {
    #[serde(default)]
    id: String,
}

#[derive(Deserialize)]
struct UsageData {
    #[serde(default)]
    used: f64,
    resets_at: Option<String>,
}

#[derive(Deserialize)]
struct ErrorData {
    error: Option<String>,
    detail: Option<String>,
    #[serde(default)]
    data: Value,
}

fn parse_event(event: &str, data: &str) -> AssistantEvent {
    match event {
        "text" => match serde_json::from_str::<TextData>(data) {
            Ok(value) => AssistantEvent::Text { text: value.text },
            Err(_) => AssistantEvent::Unknown {
                event: event.to_string(),
                data: data.to_string(),
            },
        },
        "tool" => match serde_json::from_str::<ToolData>(data) {
            Ok(value) => AssistantEvent::Tool {
                name: value.name,
                extra: Default::default(),
            },
            Err(_) => AssistantEvent::Unknown {
                event: event.to_string(),
                data: data.to_string(),
            },
        },
        "support" => match serde_json::from_str::<SupportData>(data) {
            Ok(value) => AssistantEvent::Support {
                id: value.id,
                extra: Default::default(),
            },
            Err(_) => AssistantEvent::Unknown {
                event: event.to_string(),
                data: data.to_string(),
            },
        },
        "usage" => match serde_json::from_str::<UsageData>(data) {
            Ok(value) => AssistantEvent::Usage {
                used: value.used,
                resets_at: value.resets_at,
                extra: Default::default(),
            },
            Err(_) => AssistantEvent::Unknown {
                event: event.to_string(),
                data: data.to_string(),
            },
        },
        "error" => match serde_json::from_str::<ErrorData>(data) {
            Ok(value) => AssistantEvent::Error {
                error: value.error,
                detail: value.detail,
                data: value.data,
            },
            Err(_) => AssistantEvent::Unknown {
                event: event.to_string(),
                data: data.to_string(),
            },
        },
        "done" => AssistantEvent::Done,
        other => AssistantEvent::Unknown {
            event: other.to_string(),
            data: data.to_string(),
        },
    }
}
