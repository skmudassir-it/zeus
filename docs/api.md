# Zeus API Reference

## Built-in Tools

These tools are available to the LLM and via MCP.

### read_sensor

Read a hardware sensor value.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| sensor | string | yes | Sensor name: `temperature`, `humidity`, `light`, `motion` |

```json
// Request
{"name": "read_sensor", "arguments": {"sensor": "temperature"}}

// Response
{"temperature": 24.5, "unit": "celsius"}
```

### gpio_write

Set a GPIO pin HIGH or LOW.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| pin | integer | yes | GPIO pin number |
| state | boolean | yes | `true` = HIGH, `false` = LOW |

```json
// Request
{"name": "gpio_write", "arguments": {"pin": 2, "state": true}}

// Response
{"success": true, "pin": 2, "state": "high"}
```

### gpio_read

Read the state of a GPIO pin.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| pin | integer | yes | GPIO pin number |

### display_text

Show text on the built-in LCD display.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| text | string | yes | Text to display |
| size | string | no | `small`, `medium`, `large` (default: `medium`) |

### speak

Speak text through the speaker using TTS.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| text | string | yes | Text to speak |

### http_get

Make an HTTP GET request. Useful for fetching data from APIs.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| url | string | yes | Full URL to fetch |

### get_system_info

Get system information. No parameters required.

```json
// Response
{
  "free_heap": 241664,
  "uptime_secs": 420,
  "wifi_rssi": -45,
  "wifi_ip": "192.168.1.100",
  "memory_entries": 3,
  "firmware_version": "0.1.0"
}
```

### save_memory

Save a key-value fact to local memory.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| key | string | yes | Memory key |
| value | string | yes | Value to remember |

### recall_memory

Recall a fact from local memory by key.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| key | string | yes | Memory key |

### set_config

Update a configuration value at runtime. Changes persist to LittleFS.

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| key | string | yes | Config path, e.g. `llm.model` |
| value | string | yes | New value |

### reboot

Reboot the device. No parameters required.

## MCP Server API

Zeus exposes its tools via MCP (Model Context Protocol) on TCP port 9100.

### tools/list

List all available tools.

```json
// Request
{"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}

// Response
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "tools": [
      {
        "name": "read_sensor",
        "description": "Read a hardware sensor value",
        "inputSchema": {
          "type": "object",
          "properties": {
            "sensor": {"type": "string", "description": "Sensor name"}
          },
          "required": ["sensor"]
        }
      }
    ]
  }
}
```

### tools/call

Execute a tool.

```json
// Request
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "tools/call",
  "params": {
    "name": "read_sensor",
    "arguments": {"sensor": "temperature"}
  }
}

// Response
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "content": [{"type": "text", "text": "24.5°C"}]
  }
}
```

## Telegram Bot Commands

When connected via Telegram, Zeus responds to these slash commands:

| Command | Description |
|---------|-------------|
| `/status` | Show system status (WiFi, heap, uptime) |
| `/sensors` | Read all sensors |
| `/memory` | List saved memories |
| `/config` | Show current configuration (sanitized) |
| `/reset` | Reset conversation |
| `/reboot` | Reboot the device |

## HTTP API

When WiFi is connected, Zeus optionally exposes a simple HTTP API.

### GET /status

```json
{
  "name": "Zeus",
  "version": "0.1.0",
  "uptime_secs": 3600,
  "wifi_rssi": -45,
  "free_heap": 180000,
  "memory_entries": 5
}
```

### POST /chat

Send a message directly to the agent.

```json
// Request
{"message": "What's the temperature?"}

// Response (synchronous)
{"response": "The current temperature is 24.5°C.", "tools_called": ["read_sensor"]}
```

## Configuration Reference

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `llm.provider` | string | `deepseek` | LLM provider |
| `llm.base_url` | string | `https://api.deepseek.com/v1` | API endpoint |
| `llm.api_key` | string | — | API key |
| `llm.model` | string | `deepseek-v4-pro` | Model name |
| `llm.max_tokens` | u32 | 2048 | Max response tokens |
| `llm.temperature` | f32 | 0.0 | Sampling temperature |
| `wifi.ssid` | string | — | WiFi network name |
| `wifi.password` | string | — | WiFi password |
| `agent.name` | string | `Zeus` | Agent display name |
| `agent.max_turns` | u32 | 30 | Max LLM turns per message |
| `agent.system_prompt` | string | *(Zeus prompt)* | System instructions |
| `hardware.brightness` | u8 | 128 | Display brightness (0-255) |
| `hardware.mic_gain` | u8 | 50 | Microphone gain (0-100) |
| `hardware.speaker_volume` | u8 | 70 | Speaker volume (0-100) |
| `gateway.telegram_enabled` | bool | false | Enable Telegram bot |
| `gateway.telegram_token` | string | — | Bot token from @BotFather |
| `gateway.poll_interval_secs` | u64 | 5 | Telegram poll interval |
| `mcp.server_enabled` | bool | false | Enable MCP server |
| `mcp.server_port` | u16 | 9100 | MCP TCP port |
| `mcp.upstream_servers` | []string | [] | Upstream MCP server URLs |
