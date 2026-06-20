//! Zeus — Hermes AI Agent Runtime for ESP32-S3
//!
//! #![no_std]
//! #![no_main]
//!
//! A Chat-as-Coding Edge Agent Framework in Rust.
//! Runs AI agents directly on ESP32-S3 microcontrollers.
//!
//! Powered by:
//!   - Embassy async runtime
//!   - DeepSeek / OpenAI LLM APIs
//!   - LittleFS for persistent storage
//!   - MCP for tool interoperability
//!
//! Usage:
//!   1. Copy `config.example.toml` to `config.toml` on LittleFS
//!   2. Edit with your WiFi credentials and API key
//!   3. Flash: `cargo run --release`
//!   4. Zeus boots, connects, and awaits messages via Telegram or MCP

#![no_std]
#![no_main]
#![allow(async_fn_in_trait)]

mod config;
mod llm;
mod agent;
mod hardware;
mod gateway;

use config::ZeusConfig;

// ── Panic handler ───────────────────────────────────────
// ESP32 uses a custom panic handler provided by the HAL.
// For esp-hal / esp-idf-hal, this is handled automatically.

#[cfg(feature = "defmt-log")]
use defmt_rtt as _;

// ── Embassy task ────────────────────────────────────────

#[embassy_executor::main]
async fn main(spawner: embassy_executor::Spawner) {
    // Initialize logging
    #[cfg(feature = "defmt-log")]
    defmt::info!("Zeus booting...");

    // ── 1. Load configuration ──
    // In production, this reads from LittleFS /config.toml
    // For now, use compile-time defaults
    let config = ZeusConfig::default();

    // Validate critical config
    if config.wifi.ssid.is_empty() {
        defmt::error!("WiFi SSID not configured! Set in config.toml.");
        loop { embassy_time::Timer::after_secs(10).await; }
    }
    if config.llm.api_key.is_empty() || config.llm.api_key.starts_with("sk-your-") {
        defmt::warn!("API key not set or is placeholder. LLM calls will not work.");
    }

    // ── 2. Initialize WiFi ──
    let mut wifi = hardware::wifi::WifiManager::new(config.wifi.clone());

    match wifi.connect().await {
        Ok(()) => defmt::info!("WiFi connected! IP: {:?}", wifi.ip()),
        Err(e) => {
            defmt::error!("WiFi failed: {}", e);
            // On real hardware, we'd retry or enter AP mode for config
        }
    }

    // ── 3. Mount storage ──
    let mut storage = hardware::storage::Storage::new();
    if let Err(e) = storage.mount() {
        defmt::warn!("Storage mount failed: {} (continuing with in-memory only)", e);
    }

    // ── 4. Initialize hardware ──
    let mut audio = hardware::audio::Audio::new();
    audio.init().ok();

    let mut sensors = hardware::sensors::Sensors::new();
    sensors.init().ok();

    // ── 5. Initialize agent ──
    let mut agent_loop = agent::AgentLoop::new(config.clone());

    // ── 6. Start gateway tasks ──
    if config.gateway.telegram_enabled && !config.gateway.telegram_token.is_empty() {
        let token = config.gateway.telegram_token.clone();
        spawner.spawn(telegram_task(token)).ok();
    }

    // ── 7. Start MCP server ──
    if config.mcp.server_enabled {
        let port = config.mcp.server_port;
        spawner.spawn(mcp_server_task(port)).ok();
    }

    // ── 8. Main loop ──
    // In a real implementation, triggers come from:
    //   - Telegram long-poll (via telegram_task)
    //   - MCP client connections
    //   - Hardware interrupts (buttons, PIR sensor)
    //   - Timer ticks
    //
    // Here we run a simple periodic status update.
    loop {
        embassy_time::Timer::after_secs(60).await;

        // Heartbeat — log system stats
        let mem = agent_loop.memory();
        defmt::info!(
            "Zeus heartbeat — WiFi: {}dBm, Memory entries: {}",
            wifi.rssi().unwrap_or(0),
            mem.len(),
        );
    }
}

// ── Gateway tasks ───────────────────────────────────────

/// Telegram long-polling task
#[embassy_executor::task]
async fn telegram_task(token: String) {
    let mut bot = gateway::telegram::TelegramBot::new(&token);
    defmt::info!("Telegram bot starting...");
    if let Err(e) = bot.run().await {
        defmt::error!("Telegram bot error: {}", e);
    }
}

/// MCP server task
#[embassy_executor::task]
async fn mcp_server_task(port: u16) {
    let mut server = gateway::mcp::McpServer::new(port);
    server.register_tools(llm::standard_tools());
    defmt::info!("MCP server starting on port {}...", port);
    if let Err(e) = server.start().await {
        defmt::error!("MCP server error: {}", e);
    }
}
