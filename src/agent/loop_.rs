//! Main Agent Loop
//!
//! The heart of Zeus — runs the sense → think → act → respond cycle.
//! Each turn: check for incoming messages, send to LLM, execute tool calls,
//! deliver responses back via the active gateway.

use crate::config::ZeusConfig;
use crate::llm::{LlmClient, ToolDef, standard_tools};
use crate::agent::memory::AgentMemory;

/// Represents an incoming trigger for the agent loop
pub enum Trigger {
    /// Text message from IM gateway
    Message { from: String, text: String },
    /// Hardware event (button press, sensor threshold)
    Event { source: String, data: String },
    /// Timer tick for periodic tasks
    Timer,
}

/// Outcome of processing a turn
pub enum ActionResult {
    /// Text response to deliver
    Response(String),
    /// Tool call was executed, loop should continue
    ToolExecuted { name: String, result: String },
    /// Nothing to do
    NoOp,
    /// Fatal error — reboot recommended
    Error(String),
}

/// The agent loop state machine
pub struct AgentLoop {
    config: ZeusConfig,
    client: LlmClient,
    memory: AgentMemory,
    tools: Vec<ToolDef>,
}

impl AgentLoop {
    /// Create a new agent loop instance
    pub fn new(config: ZeusConfig) -> Self {
        let mut client = LlmClient::new(config.llm.clone());
        client.set_system_prompt(&config.agent.system_prompt);

        Self {
            config,
            client,
            memory: AgentMemory::new(),
            tools: standard_tools(),
        }
    }

    /// Process one turn of the agent loop
    ///
    /// Call this when a trigger arrives (message, event, timer).
    /// Returns an ActionResult describing what happened.
    ///
    /// NOTE: The actual HTTP call to the LLM is platform-specific.
    /// On ESP32, this would use `reqwless` or `esp-idf-svc::http`.
    /// This implementation provides the structure; the transport
    /// is wired in `main.rs` based on the selected HAL.
    pub fn process_turn(&mut self, trigger: Trigger) -> ActionResult {
        match trigger {
            Trigger::Message { from, text } => {
                // Inject memory context into the message
                let memory_ctx = self.memory.render_context();
                let full_text = if memory_ctx.is_empty() {
                    text
                } else {
                    format!("[Memory: {}]\n\n{}", memory_ctx, text)
                };

                // Add user message to conversation
                self.client.add_user_message(&full_text);

                // Build request with tool definitions
                let _request_body = self.client.build_request(Some(&self.tools));

                // ═══ PLATFORM HOOK ═══
                // The actual HTTP POST happens here via the platform HAL.
                // Returns a ChatResponse with either a text message or tool calls.
                //
                // Pseudocode for the ESP32 implementation:
                //
                // let response = http_client
                //     .post(&config.llm.base_url)
                //     .header("Authorization", &format!("Bearer {}", config.llm.api_key))
                //     .body(request_body)
                //     .send()?;
                //
                // let chat_response: ChatResponse = serde_json::from_slice(&response)?;
                // match chat_response.choices[0].message {
                //     msg if msg.tool_calls.is_some() => { /* dispatch tools */ }
                //     msg => ActionResult::Response(msg.content)
                // }

                ActionResult::Response(format!(
                    "[Zeus received from {}]: {}\n(LLM call would happen here on real hardware)",
                    from, text
                ))
            }
            Trigger::Event { source, data } => {
                ActionResult::Response(format!("Event from {}: {}", source, data))
            }
            Trigger::Timer => {
                // Periodic tasks: check sensor thresholds, notify if needed
                ActionResult::NoOp
            }
        }
    }

    /// Execute a tool call and return the result
    pub fn execute_tool(&mut self, name: &str, args: &str) -> ActionResult {
        match name {
            "read_sensor" => {
                ActionResult::ToolExecuted {
                    name: name.into(),
                    result: r#"{"temperature": 24.5, "humidity": 62.0}"#.into(),
                }
            }
            "gpio_write" => {
                ActionResult::ToolExecuted {
                    name: name.into(),
                    result: r#"{"success": true}"#.into(),
                }
            }
            "gpio_read" => {
                ActionResult::ToolExecuted {
                    name: name.into(),
                    result: r#"{"pin": 2, "state": true}"#.into(),
                }
            }
            "display_text" => {
                ActionResult::ToolExecuted {
                    name: name.into(),
                    result: r#"{"displayed": true}"#.into(),
                }
            }
            "speak" => {
                ActionResult::ToolExecuted {
                    name: name.into(),
                    result: r#"{"spoken": true}"#.into(),
                }
            }
            "get_system_info" => {
                ActionResult::ToolExecuted {
                    name: name.into(),
                    result: r#"{"free_heap": 241664, "uptime_secs": 420, "wifi_rssi": -45}"#.into(),
                }
            }
            "save_memory" => {
                // Parse args to get key/value
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(args) {
                    let key = v["key"].as_str().unwrap_or("unknown");
                    let value = v["value"].as_str().unwrap_or("");
                    self.memory.set(key, value);
                }
                ActionResult::ToolExecuted {
                    name: name.into(),
                    result: r#"{"saved": true}"#.into(),
                }
            }
            "recall_memory" => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(args) {
                    let key = v["key"].as_str().unwrap_or("");
                    let value = self.memory.get(key);
                    return ActionResult::ToolExecuted {
                        name: name.into(),
                        result: format!(r#"{{"key": "{}", "value": "{}"}}"#, key, value),
                    };
                }
                ActionResult::Error("Invalid args".into())
            }
            _ => ActionResult::Error(format!("Unknown tool: {}", name)),
        }
    }

    /// Reset the conversation (e.g. after /new command)
    pub fn reset_conversation(&mut self) {
        self.client.messages.clear();
        self.client.set_system_prompt(&self.config.agent.system_prompt);
    }

    /// Get a reference to the agent memory
    pub fn memory(&self) -> &AgentMemory {
        &self.memory
    }

    /// Get mutable reference to agent memory
    pub fn memory_mut(&mut self) -> &mut AgentMemory {
        &mut self.memory
    }
}
