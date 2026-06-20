//! Zeus Configuration System
//!
//! Reads `config.toml` from the LittleFS partition at boot.
//! Falls back to compile-time defaults if no config is present.
//!
//! Config can be updated at runtime via the Zeus agent tools (e.g. `/config set llm.api_key ...`),
//! which writes back to the LittleFS partition.

use serde::{Deserialize, Serialize};

/// Root configuration for Zeus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZeusConfig {
    /// LLM provider configuration
    #[serde(default)]
    pub llm: LlmConfig,

    /// WiFi configuration
    #[serde(default)]
    pub wifi: WifiConfig,

    /// Agent behaviour
    #[serde(default)]
    pub agent: AgentConfig,

    /// Hardware configuration
    #[serde(default)]
    pub hardware: HardwareConfig,

    /// IM Gateway
    #[serde(default)]
    pub gateway: GatewayConfig,

    /// MCP (Model Context Protocol)
    #[serde(default)]
    pub mcp: McpConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    /// Provider: "openai", "anthropic", "deepseek", "custom"
    #[serde(default = "default_llm_provider")]
    pub provider: String,

    /// API endpoint URL
    #[serde(default = "default_openai_url")]
    pub base_url: String,

    /// API key (consider using secrets.toml or NVS for production)
    #[serde(default)]
    pub api_key: String,

    /// Model name to use
    #[serde(default = "default_model")]
    pub model: String,

    /// Max tokens per response
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,

    /// Temperature (0.0–2.0)
    #[serde(default)]
    pub temperature: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WifiConfig {
    /// SSID
    #[serde(default)]
    pub ssid: String,

    /// Password
    #[serde(default)]
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// Maximum turns per agent loop iteration
    #[serde(default = "default_max_turns")]
    pub max_turns: u32,

    /// System prompt for the agent
    #[serde(default = "default_system_prompt")]
    pub system_prompt: String,

    /// Agent name shown in IM
    #[serde(default = "default_agent_name")]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareConfig {
    /// Display backlight brightness (0-255)
    #[serde(default = "default_brightness")]
    pub brightness: u8,

    /// Microphone gain (0-100)
    #[serde(default = "default_mic_gain")]
    pub mic_gain: u8,

    /// Speaker volume (0-100)
    #[serde(default = "default_speaker_volume")]
    pub speaker_volume: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    /// Enable Telegram bot
    #[serde(default)]
    pub telegram_enabled: bool,

    /// Telegram bot token
    #[serde(default)]
    pub telegram_token: String,

    /// Polling interval in seconds for IM messages
    #[serde(default = "default_poll_interval")]
    pub poll_interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConfig {
    /// Enable MCP server mode
    #[serde(default)]
    pub server_enabled: bool,

    /// MCP server port (TCP)
    #[serde(default = "default_mcp_port")]
    pub server_port: u16,

    /// MCP client: comma-separated URLs of upstream MCP servers
    #[serde(default)]
    pub upstream_servers: Vec<String>,
}

// ── Defaults ────────────────────────────────────────────

impl Default for ZeusConfig {
    fn default() -> Self {
        Self {
            llm: LlmConfig::default(),
            wifi: WifiConfig::default(),
            agent: AgentConfig::default(),
            hardware: HardwareConfig::default(),
            gateway: GatewayConfig::default(),
            mcp: McpConfig::default(),
        }
    }
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: default_llm_provider(),
            base_url: default_openai_url(),
            api_key: String::new(),
            model: default_model(),
            max_tokens: default_max_tokens(),
            temperature: 0.0,
        }
    }
}

impl Default for WifiConfig {
    fn default() -> Self {
        Self {
            ssid: String::new(),
            password: String::new(),
        }
    }
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_turns: default_max_turns(),
            system_prompt: default_system_prompt(),
            name: default_agent_name(),
        }
    }
}

impl Default for HardwareConfig {
    fn default() -> Self {
        Self {
            brightness: default_brightness(),
            mic_gain: default_mic_gain(),
            speaker_volume: default_speaker_volume(),
        }
    }
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            telegram_enabled: false,
            telegram_token: String::new(),
            poll_interval_secs: default_poll_interval(),
        }
    }
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            server_enabled: false,
            server_port: default_mcp_port(),
            upstream_servers: Vec::new(),
        }
    }
}

fn default_llm_provider() -> String { "deepseek".into() }
fn default_openai_url() -> String { "https://api.deepseek.com/v1".into() }
fn default_model() -> String { "deepseek-v4-pro".into() }
fn default_max_tokens() -> u32 { 2048 }
fn default_max_turns() -> u32 { 30 }
fn default_agent_name() -> String { "Zeus".into() }
fn default_system_prompt() -> String {
    "You are Zeus, a Hermes AI agent running on an ESP32-S3 microcontroller. \
     You are helpful, concise, and resource-efficient. \
     You have access to hardware sensors (temperature, motion, light), \
     GPIO pins, a display, and a speaker. \
     When asked, you can read sensor data, control outputs, \
     or interact with the physical world through your tools."
    .into()
}
fn default_brightness() -> u8 { 128 }
fn default_mic_gain() -> u8 { 50 }
fn default_speaker_volume() -> u8 { 70 }
fn default_poll_interval() -> u64 { 5 }
fn default_mcp_port() -> u16 { 9100 }

// ── Config loading ─────────────────────────────────────

/// Load config from a TOML string, merging with defaults
pub fn load_from_toml(toml_str: &str) -> Result<ZeusConfig, toml::de::Error> {
    let mut cfg: ZeusConfig = toml::from_str(toml_str)?;
    // Merge with defaults for any missing fields
    let defaults = ZeusConfig::default();
    if cfg.llm.provider.is_empty() { cfg.llm.provider = defaults.llm.provider; }
    if cfg.llm.base_url.is_empty() { cfg.llm.base_url = defaults.llm.base_url; }
    if cfg.llm.model.is_empty() { cfg.llm.model = defaults.llm.model; }
    if cfg.agent.name.is_empty() { cfg.agent.name = defaults.agent.name; }
    if cfg.agent.system_prompt.is_empty() { cfg.agent.system_prompt = defaults.agent.system_prompt; }
    Ok(cfg)
}

/// Generate a default config.toml for first-time setup
pub fn default_config_toml() -> String {
    r#"# Zeus Configuration
# Copy this to config.toml on the LittleFS partition and edit as needed.

[llm]
provider = "deepseek"
base_url = "https://api.deepseek.com/v1"
api_key = "sk-your-deepseek-api-key"
model = "deepseek-v4-pro"
max_tokens = 2048
temperature = 0.0

[wifi]
ssid = "YourWiFiSSID"
password = "YourWiFiPassword"

[agent]
name = "Zeus"
max_turns = 30
system_prompt = "You are Zeus, a Hermes AI agent running on an ESP32-S3."

[hardware]
brightness = 128
mic_gain = 50
speaker_volume = 70

[gateway]
telegram_enabled = false
telegram_token = ""
poll_interval_secs = 5

[mcp]
server_enabled = false
server_port = 9100
upstream_servers = []
"#
    .to_string()
}
