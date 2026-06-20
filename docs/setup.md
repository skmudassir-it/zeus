# Zeus Setup Guide

## Hardware Requirements

- **ESP32-S3 board** with at least 8MB PSRAM (M5Stack CoreS3 or ESP32-S3-BOX recommended)
- USB-C cable for flashing and power
- WiFi network with internet access

## Software Prerequisites

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### 2. Install ESP32 Toolchain

```bash
# Install nightly Rust (required for Xtensa)
rustup toolchain install nightly --component rust-src

# Add ESP32 target
rustup target add xtensa-esp32s3-none-elf

# Install build tools
cargo install espflash cargo-espflash ldproxy

# Verify
rustup show
```

### 3. Optional: ESP-IDF

If you need ESP-IDF for advanced features (BLE, camera):

```bash
cargo install espup
espup install
```

## Configuration

### 1. Create config.toml

```bash
cp config.example.toml config.toml
```

### 2. Edit config.toml

Minimum required settings:

```toml
[wifi]
ssid = "YourWiFiSSID"
password = "YourWiFiPassword"

[llm]
api_key = "sk-your-deepseek-api-key"
# Or use OpenAI:
# provider = "openai"
# base_url = "https://api.openai.com/v1"
# model = "gpt-4o-mini"
```

### 3. For Telegram

Create a bot with [@BotFather](https://t.me/BotFather):

```toml
[gateway]
telegram_enabled = true
telegram_token = "123456789:ABCdefGHIjklMNOpqrsTUVwxyz"
```

## Build

### Development Build

```bash
cargo build
```

### Release Build (smaller, optimized)

```bash
cargo build --release
```

The binary will be at `target/xtensa-esp32s3-none-elf/release/zeus`.

## Flash

### First Flash

```bash
# Flash and monitor
cargo run --release

# Or use espflash directly
espflash flash --monitor target/xtensa-esp32s3-none-elf/release/zeus
```

### Flash Settings

| Parameter | Value |
|-----------|-------|
| Baud rate | 921600 |
| Flash mode | DIO |
| Flash size | 16MB |
| Partition table | Default (with LittleFS) |

## Verify

### Serial Monitor

```
I (342) zeus: Zeus booting...
I (452) zeus: WiFi connected! IP: 192.168.1.100
I (512) zeus: Storage mounted
I (523) zeus: Agent initialized
I (534) zeus: Telegram bot starting...
I (545) zeus: Zeus heartbeat — WiFi: -45dBm, Memory entries: 0
```

### Telegram Test

Send your bot a message: "Hello Zeus, what sensors do you have?"

Expected response: "I have access to: temperature, humidity, light, and motion sensors. I can also control GPIO pins and display text."

## Troubleshooting

### "WiFi failed"

- Check SSID and password in config.toml
- Ensure 2.4GHz network (ESP32-S3 doesn't support 5GHz)
- Try moving closer to router

### "API key not set"

- Make sure `api_key` in config.toml doesn't start with `sk-your-`
- Test the key with curl: `curl -H "Authorization: Bearer YOUR_KEY" https://api.deepseek.com/v1/models`

### Build errors

```bash
# Ensure Xtensa target is installed
rustup target list | grep xtensa

# If missing:
rustup target add xtensa-esp32s3-none-elf

# Clean rebuild
cargo clean && cargo build
```

### Flash fails

- Hold BOOT button while plugging in USB
- Try lower baud rate: `espflash flash --baud 115200`
- Check USB cable (some are power-only)

## Next Steps

- [API Reference](api.md) — Available tools and endpoints
- [Adding a Board](flashing.md) — Port Zeus to a new ESP32 board
- [ARCHITECTURE.md](../ARCHITECTURE.md) — Internal design
