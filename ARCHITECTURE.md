# Zeus Architecture

## High-Level Design

Zeus follows a layered architecture with clean separation between agent logic, hardware abstraction, and platform gateways.

```
┌──────────────────────────────────────────────────────────────┐
│                        AGENT LAYER                           │
│  ┌──────────────┐  ┌──────────────┐  ┌───────────────────┐  │
│  │  AgentLoop   │  │  AgentMemory │  │   ToolRegistry    │  │
│  │              │  │              │  │                   │  │
│  │ sense→think  │  │ key-value    │  │ dynamic dispatch  │  │
│  │ →act→respond │  │ facts w/     │  │ fn(name, args)    │  │
│  │              │  │ confidence   │  │ → ToolResult      │  │
│  └──────┬───────┘  └──────────────┘  └───────────────────┘  │
│         │                                                     │
├─────────┼─────────────────────────────────────────────────────┤
│         │                LLM LAYER                            │
│  ┌──────▼───────┐  ┌──────────────────────────────────────┐  │
│  │  LlmClient   │  │  ToolBuilder → standard_tools()      │  │
│  │              │  │                                      │  │
│  │ conversation │  │  11 built-in tools exposed to LLM    │  │
│  │ history +    │  │  (sensors, GPIO, display, speak,     │  │
│  │ API client   │  │   memory, http, config, system)      │  │
│  └──────────────┘  └──────────────────────────────────────┘  │
├──────────────────────────────────────────────────────────────┤
│                    HARDWARE LAYER                             │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────┐ ┌───────┐  │
│  │ Display  │ │  Audio   │ │ Sensors  │ │ WiFi │ │Storage│  │
│  │ ILI9341/ │ │ I2S mic  │ │ BME280   │ │ esp- │ │Little │  │
│  │ ST7789   │ │ speaker  │ │ BH1750   │ │ wifi │ │  FS   │  │
│  └──────────┘ └──────────┘ └──────────┘ └──────┘ └───────┘  │
├──────────────────────────────────────────────────────────────┤
│                  PLATFORM LAYER                               │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐   │
│  │  Telegram    │  │  MCP Server  │  │   MCP Client     │   │
│  │  long-poll   │  │  TCP server  │  │   tool discovery │   │
│  └──────────────┘  └──────────────┘  └──────────────────┘   │
└──────────────────────────────────────────────────────────────┘
```

## Agent Loop

The agent loop is the heart of Zeus. Each turn follows a 4-phase cycle:

```
TRIGGER ──▶ SENSE ──▶ THINK ──▶ ACT ──▶ RESPOND
   │                                          │
   │  Message from Telegram                    │
   │  Hardware event (button, PIR)             │  Text response
   │  Timer tick                               │  Tool execution result
   │  MCP request                              │  Display update
   │                                          │  Audio feedback
   └──────────────────────────────────────────┘
```

### Phase Details

**1. SENSE**
- Read incoming trigger (message text, event data)
- Load relevant memory context
- Assemble conversation history

**2. THINK**
- Build LLM request with tool definitions
- POST to LLM API (DeepSeek / OpenAI)
- Parse response: text or tool_calls

**3. ACT**
- If tool_calls: dispatch each to ToolRegistry
- Execute platform-specific handlers
- Collect results

**4. RESPOND**
- If text: deliver via active gateway (Telegram, MCP)
- If tool results: feed back to LLM for next turn
- Update display, play notification sound

## Memory System

Zeus stores key-value facts learned during conversations:

```
MemoryEntry {
    value: String,
    updated_at: u64,      // Unix timestamp
    confidence: u8,       // 0-10, incremented on corroboration
}
```

- **Capacity**: Up to 100 entries (configurable)
- **Eviction**: LRU when full
- **Persistence**: Serialized to JSON on LittleFS
- **Context Injection**: Rendered as compact text before each LLM call

### Memory Flow

```
User: "My name is Shaik"
  → save_memory(key="user_name", value="Shaik")
  → confidence: 1/10

User: "Remember I prefer dark mode"
  → save_memory(key="preference_theme", value="dark")
  → confidence: 1/10

Next conversation:
  → render_context() → "Relevant remembered facts:\n  - user_name: Shaik\n  - preference_theme: dark"
  → Injected into system message before LLM call
```

## Tool System

### Registration

Tools are registered at startup via `standard_tools()` and can be extended at runtime via MCP client connections.

```rust
let mut registry = ToolRegistry::new();
registry.register(
    ToolBuilder::new("read_sensor", "Read a sensor")
        .add_param("sensor", "string", "Sensor name", true)
        .build(),
    |args| {
        // Parse args, read sensor, return ToolResult
        ToolResult { success: true, data: sensor_json }
    },
);
```

### Dynamic Dispatch

```
LLM calls: tool_calls = [{
    function: { name: "read_sensor", arguments: '{"sensor": "temperature"}' }
}]

Zeus dispatches:
  registry.dispatch("read_sensor", '{"sensor": "temperature"}')
  → handler function → ToolResult { data: '{"temperature": 24.5}' }
  → Result injected back into conversation as "tool" role message
```

## MCP Integration

### Server Mode

Zeus runs a TCP server on port 9100 implementing the [MCP protocol](https://spec.modelcontextprotocol.io/).

Other AI agents connect and discover:
- `tools/list` — All registered Zeus tools (GPIO, sensors, display, etc.)
- `tools/call` — Execute any tool by name with arguments

### Client Mode

Zeus connects to upstream MCP servers to extend its capabilities:

```toml
[mcp]
upstream_servers = ["http://home-server:9100", "http://office-sensor:9100"]
```

At boot, Zeus fetches `tools/list` from each server and merges them into its ToolRegistry.

### Protocol Flow

```
Client (other agent)          Zeus (MCP Server)          DeepSeek
      │                             │                       │
      │  tools/list ──────────────▶ │                       │
      │                             │                       │
      │  [read_sensor, gpio_write,  │                       │
      │   display_text, speak, ...] │                       │
      │ ◀───────────────────────────│                       │
      │                             │                       │
      │  tools/call ───────────────▶│                       │
      │  name: "read_sensor"        │  POST /v1/chat        │
      │  args: {sensor: "temp"}     │ ────────────────────▶ │
      │                             │                       │
      │                             │  {temperature: 24.5}   │
      │                             │ ◀──────────────────── │
      │                             │                       │
      │  {value: 24.5, unit: "C"}   │                       │
      │ ◀───────────────────────────│                       │
```

## Platform Integration

### Telegram

Uses long-polling (`getUpdates`) to receive messages. Each update:
1. Parsed into `Trigger::Message { from, text }`
2. Fed to `AgentLoop::process_turn()`
3. Response sent via `sendMessage`

### Adding a New Platform

Implement the `Gateway` trait:

```rust
trait Gateway {
    async fn start(&mut self, agent: &mut AgentLoop);
    async fn send(&self, target: &str, message: &str);
    fn stop(&mut self);
}
```

Supported platforms roadmap: Discord, Slack, WhatsApp, MQTT, Serial CLI.

## Build System

### Target Architecture

```
xtensa-esp32s3-none-elf    → ESP32-S3 (Xtensa LX7)
riscv32imac-unknown-none-elf → ESP32-C5/C6 (RISC-V)
```

### Flash Layout

```
┌──────────────┐ 0x000000
│  Bootloader  │
├──────────────┤ 0x008000
│  Partition   │
│  Table       │
├──────────────┤ 0x010000
│  NVS         │  (WiFi credentials)
├──────────────┤
│  App         │  (Zeus firmware)
│  (factory)   │
├──────────────┤
│  LittleFS    │  (config.toml, memory.json, logs)
│  (storage)   │
└──────────────┘
```

### Dependency Graph

```
main.rs
  ├── config.rs (no deps)
  ├── llm/mod.rs → config.rs
  ├── agent/
  │   ├── loop_.rs → llm, config, memory
  │   ├── memory.rs (no deps)
  │   └── tools.rs → llm
  ├── hardware/
  │   ├── wifi.rs → config
  │   └── (display, audio, sensors, storage: standalone)
  └── gateway/
      └── (telegram, mcp: standalone with platform hooks)
```
