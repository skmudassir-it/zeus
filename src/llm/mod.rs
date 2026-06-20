//! LLM Client — OpenAI-compatible API client for embedded
//!
//! Communicates with LLM providers (DeepSeek, OpenAI, Anthropic, etc.)
//! over HTTPS using `reqwless`. Supports tool-calling, streaming responses,
//! and multi-turn conversations.

use serde::{Deserialize, Serialize};
use crate::config::LlmConfig;

// ── API Types ───────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub call_type: String,
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String, // JSON string
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDef {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: FunctionDef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDef {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<ToolDef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    temperature: f32,
    stream: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChatResponse {
    pub id: Option<String>,
    pub choices: Vec<Choice>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub index: u32,
    pub message: ChatMessage,
    #[serde(default)]
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

// ── Client ──────────────────────────────────────────────

/// Stateful LLM client for a conversation
pub struct LlmClient {
    config: LlmConfig,
    /// Conversation history
    pub messages: Vec<ChatMessage>,
}

impl LlmClient {
    /// Create a new LLM client with the given config
    pub fn new(config: LlmConfig) -> Self {
        Self {
            config,
            messages: Vec::new(),
        }
    }

    /// Set the system prompt (first message)
    pub fn set_system_prompt(&mut self, prompt: &str) {
        self.messages.insert(0, ChatMessage {
            role: Role::System,
            content: prompt.to_string(),
            tool_calls: None,
            tool_call_id: None,
        });
    }

    /// Add a user message to the conversation
    pub fn add_user_message(&mut self, content: &str) {
        self.messages.push(ChatMessage {
            role: Role::User,
            content: content.to_string(),
            tool_calls: None,
            tool_call_id: None,
        });
    }

    /// Add an assistant message (with optional tool calls)
    pub fn add_assistant_message(&mut self, content: &str, tool_calls: Option<Vec<ToolCall>>) {
        self.messages.push(ChatMessage {
            role: Role::Assistant,
            content: content.to_string(),
            tool_calls,
            tool_call_id: None,
        });
    }

    /// Build the JSON request body
    pub fn build_request(&self, tools: Option<&[ToolDef]>) -> serde_json::Result<String> {
        let req = ChatRequest {
            model: self.config.model.clone(),
            messages: self.messages.clone(),
            tools: tools.map(|t| t.to_vec()),
            max_tokens: Some(self.config.max_tokens),
            temperature: self.config.temperature,
            stream: false, // We don't support SSE streaming on ESP32 yet
        };
        serde_json::to_string(&req)
    }

    /// Parse a response JSON string
    pub fn parse_response(json: &str) -> serde_json::Result<ChatResponse> {
        serde_json::from_str(json)
    }
}

// ── Builder ─────────────────────────────────────────────

/// Convenience builder for creating tool definitions
pub struct ToolBuilder {
    name: String,
    description: String,
    parameters: serde_json::Value,
}

impl ToolBuilder {
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
        }
    }

    pub fn add_param(mut self, name: &str, typ: &str, description: &str, required: bool) -> Self {
        if let Some(props) = self.parameters["properties"].as_object_mut() {
            props.insert(name.to_string(), serde_json::json!({
                "type": typ,
                "description": description
            }));
        }
        if required {
            if let Some(req) = self.parameters["required"].as_array_mut() {
                req.push(serde_json::Value::String(name.to_string()));
            }
        }
        self
    }

    pub fn build(self) -> ToolDef {
        ToolDef {
            tool_type: "function".to_string(),
            function: FunctionDef {
                name: self.name,
                description: self.description,
                parameters: self.parameters,
            },
        }
    }
}

// ── Helpers ─────────────────────────────────────────────

/// Build the standard tool definitions available to Zeus
pub fn standard_tools() -> Vec<ToolDef> {
    vec![
        ToolBuilder::new("read_sensor", "Read a hardware sensor value")
            .add_param("sensor", "string", "Sensor name: temperature, humidity, light, motion", true)
            .build(),

        ToolBuilder::new("gpio_write", "Set a GPIO pin HIGH or LOW")
            .add_param("pin", "integer", "GPIO pin number", true)
            .add_param("state", "boolean", "true = HIGH, false = LOW", true)
            .build(),

        ToolBuilder::new("gpio_read", "Read the state of a GPIO pin")
            .add_param("pin", "integer", "GPIO pin number", true)
            .build(),

        ToolBuilder::new("display_text", "Show text on the built-in display")
            .add_param("text", "string", "Text to display", true)
            .add_param("size", "string", "small, medium, or large", false)
            .build(),

        ToolBuilder::new("speak", "Speak text through the speaker")
            .add_param("text", "string", "Text to speak", true)
            .build(),

        ToolBuilder::new("http_get", "Make an HTTP GET request")
            .add_param("url", "string", "URL to fetch", true)
            .build(),

        ToolBuilder::new("set_config", "Update a configuration value at runtime")
            .add_param("key", "string", "Config key (e.g. 'llm.model')", true)
            .add_param("value", "string", "New value", true)
            .build(),

        ToolBuilder::new("get_system_info", "Get system information (free heap, uptime, WiFi RSSI)")
            .build(),

        ToolBuilder::new("reboot", "Reboot the device")
            .build(),

        ToolBuilder::new("save_memory", "Save a key-value fact to local memory")
            .add_param("key", "string", "Memory key", true)
            .add_param("value", "string", "Value to remember", true)
            .build(),

        ToolBuilder::new("recall_memory", "Recall a fact from local memory by key")
            .add_param("key", "string", "Memory key", true)
            .build(),
    ]
}
