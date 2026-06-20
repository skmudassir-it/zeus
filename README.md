# Zeus ⚡ — Hermes AI Agent for ESP32-S3

**Chat-as-Coding Edge Agent Framework in Rust**

Zeus is an AI agent runtime that runs directly on ESP32-S3 microcontrollers. It brings the [Hermes Agent](https://github.com/NousResearch/hermes-agent) philosophy to the edge — local sensing, decision-making, and execution through natural conversation. Built in Rust for safety and performance.

Inspired by [ESP-Claw](https://esp-claw.com) by Espressif.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://rust-lang.org)
[![ESP32-S3](https://img.shields.io/badge/Chip-ESP32--S3-green.svg)](https://espressif.com)

## 🌟 Why Zeus?

Traditional IoT stops at connectivity. Devices connect but don't think. Zeus pushes the Agent Runtime onto the chip itself — turning your ESP32-S3 from a passive executor into an active AI decision center.

- **💬 Chat as Creation** — Define behaviour through conversation, not code
- **🔒 Local by Default** — Memory and sensor data stay on-device
- **⚡ Millisecond Response** — No cloud round-trip for local actions
- **🧩 MCP-Native** — Expose and consume tools via Model Context Protocol
- **🦀 Memory Safe** — Written in Rust, no buffer overflows on your $3 chip

## 📦 Supported Hardware

| Board | Display | Audio | Sensors |
|-------|---------|-------|---------|
| **M5Stack CoreS3** | ILI9342C 320×240 | I2S MEMS mic + speaker | BMI270 IMU, RTC, touch |
| **ESP32-S3-BOX** | ST7789 320×240 | ES8311 codec | 3 buttons |
| **ESP32-S3-DevKitC** | External (SPI) | External (I2S) | GPIO-based |

> Add your board! See [`boards/`](boards/) for configuration templates.

## 🚀 Quick Start

### Prerequisites

```bash
# Install Rust nightly (required for Xtensa target)
rustup toolchain install nightly --component rust-src

# Install ESP32 target
rustup target add xtensa-esp32s3-none-elf

# Install build tools
cargo install espflash cargo-espflash ldproxy
```

### Build & Flash

```bash
git clone https://github.com/skmudassir-it/zeus.git
cd zeus

# 1. Configure
cp boards/m5stack-core-s3/config.toml config.toml
# Edit config.toml with your WiFi SSID/password and DeepSeek API key

# 2. Build
cargo build --release

# 3. Flash
cargo run --release
```

### First Boot

1. Zeus boots and connects to WiFi
2. If Telegram is configured, the bot starts listening
3. Send a message to your bot: "What sensors are available?"
4. Zeus responds with available sensor readings and tools

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────┐
│                     Zeus Agent                       │
├───────────┬───────────┬───────────┬─────────────────┤
│ Agent Loop │ LLM Client │  Memory   │   Tool Registry │
├───────────┴───────────┴───────────┴─────────────────┤
│              Hardware Abstraction Layer              │
├───────────┬───────────┬───────────┬─────────────────┤
│  Display   │   Audio   │ Sensors   │  WiFi / Storage  │
├───────────┴───────────┴───────────┴─────────────────┤
│                 Embassy Async Runtime                │
├─────────────────────────────────────────────────────┤
│                    ESP32-S3                          │
└─────────────────────────────────────────────────────┘

┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│   Telegram   │────▶│  Zeus Agent  │────▶│  DeepSeek    │
│   (IM Input) │     │  (On-Chip)   │     │  (LLM Cloud) │
└──────────────┘     └──────┬───────┘     └──────────────┘
                            │
                     ┌──────▼───────┐
                     │  MCP Server  │
                     │  (TCP:9100)  │
                     └──────────────┘
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for details.

## 🔧 Configuration

Edit `config.toml` on the LittleFS partition:

```toml
[llm]
provider = "deepseek"                    # or "openai", "anthropic", "custom"
base_url = "https://api.deepseek.com/v1"
api_key = "sk-your-api-key"
model = "deepseek-v4-pro"
max_tokens = 2048

[wifi]
ssid = "MyWiFi"
password = "MyPassword"

[agent]
name = "Zeus"
max_turns = 30

[gateway]
telegram_enabled = true
telegram_token = "123456:ABC-DEF1234ghikl"

[mcp]
server_enabled = true
server_port = 9100
upstream_servers = ["http://other-agent:9100"]
```

## 🛠️ Built-in Tools

Zeus comes with these tools available to the LLM:

| Tool | Description |
|------|-------------|
| `read_sensor` | Read temperature, humidity, light, motion |
| `gpio_write` | Set GPIO pin HIGH/LOW |
| `gpio_read` | Read GPIO pin state |
| `display_text` | Show text on the built-in LCD |
| `speak` | Speak text through the speaker |
| `http_get` | Make HTTP requests |
| `get_system_info` | Free heap, uptime, WiFi RSSI |
| `save_memory` | Save a key-value fact locally |
| `recall_memory` | Recall a fact by key |
| `set_config` | Update config at runtime |
| `reboot` | Reboot the device |

## 🔌 MCP (Model Context Protocol)

Zeus is MCP-native — it can both expose its tools as an MCP server and consume tools from upstream MCP servers.

### As Server

```bash
# Other agents connect to Zeus at port 9100
# They can call: read_sensor, gpio_write, display_text, etc.
```

### As Client

```toml
[mcp]
upstream_servers = ["http://10.0.0.5:9100"]  # Discover and use remote tools
```

## 📂 Project Structure

```
zeus/
├── Cargo.toml              # Rust project config
├── rust-toolchain.toml     # Nightly toolchain for Xtensa
├── config.example.toml     # Example configuration
├── src/
│   ├── main.rs             # Entry point + task spawning
│   ├── config.rs           # Configuration system
│   ├── agent/
│   │   ├── loop_.rs        # Agent sense→think→act loop
│   │   ├── memory.rs       # Structured local memory
│   │   └── tools.rs        # Dynamic tool registry
│   ├── llm/
│   │   └── mod.rs          # LLM API client + tool defs
│   ├── hardware/
│   │   ├── display.rs      # LCD abstraction
│   │   ├── audio.rs        # I2S mic/speaker
│   │   ├── wifi.rs         # WiFi manager
│   │   ├── storage.rs      # LittleFS storage
│   │   └── sensors.rs      # Onboard sensors
│   └── gateway/
│       ├── telegram.rs     # Telegram bot long-polling
│       └── mcp.rs          # MCP server + client
├── boards/                 # Per-board pin configs
│   ├── m5stack-core-s3/
│   └── esp32-s3-box/
└── docs/
    ├── setup.md
    ├── flashing.md
    └── api.md
```

## 📊 Comparison with ESP-Claw

| Feature | ESP-Claw (C) | Zeus (Rust) |
|---------|-------------|-------------|
| Language | C (ESP-IDF) | Rust |
| Async Runtime | FreeRTOS tasks | Embassy |
| Scripting | Lua (dynamic loading) | Tool calling (native) |
| Memory Safety | Manual | Compiler-guaranteed |
| LLM Backend | OpenAI / Anthropic | OpenAI / DeepSeek / custom |
| IM Platforms | Telegram, QQ, WeChat, Feishu | Telegram (extensible) |
| Package Manager | ESP-IDF components | Cargo |
| MCP | Yes | Yes |

## 📝 License

MIT © 2026 Sk Mudassir (skmudassir-it)

## 🙏 Acknowledgements

- [Hermes Agent](https://github.com/NousResearch/hermes-agent) — The inspiration for edge AI agents
- [ESP-Claw](https://github.com/espressif/esp-claw) — Pioneered chat-coding on ESP32
- [Embassy](https://embassy.dev) — Amazing async embedded Rust framework
- [Espressif](https://espressif.com) — Making affordable AI-capable chips

---

**Built with Rust. Runs on chips that cost less than coffee.** ⚡
