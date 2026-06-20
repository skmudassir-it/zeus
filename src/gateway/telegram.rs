//! Telegram Bot Gateway
//!
//! Long-polling Telegram bot that receives messages and sends responses
//! through the Zeus agent loop.

/// Telegram bot state
pub struct TelegramBot {
    /// Bot token from @BotFather
    token: String,
    /// Last update_id for long-polling
    last_update_id: u64,
    /// Whether the bot is running
    running: bool,
}

impl TelegramBot {
    pub fn new(token: &str) -> Self {
        Self {
            token: token.to_string(),
            last_update_id: 0,
            running: false,
        }
    }

    /// Start the long-polling loop
    ///
    /// This function runs forever, polling Telegram for new messages.
    /// Each message is wrapped in a `Trigger::Message` and fed to the agent loop.
    pub async fn run(&mut self) -> Result<(), &'static str> {
        self.running = true;

        // ═══ PLATFORM HOOK ═══
        // On ESP32, this uses HTTPS via `reqwless` or `esp-idf-svc::http`.
        //
        // loop {
        //     let url = format!(
        //         "https://api.telegram.org/bot{}/getUpdates?offset={}&timeout=30",
        //         self.token,
        //         self.last_update_id + 1
        //     );
        //
        //     let response = http_client.get(&url).send().await?;
        //     let updates: TelegramResponse = serde_json::from_slice(&response)?;
        //
        //     for update in updates.result {
        //         self.last_update_id = update.update_id;
        //         if let Some(msg) = update.message {
        //             // Feed to agent loop
        //             let trigger = Trigger::Message {
        //                 from: msg.from.unwrap_or_default().username,
        //                 text: msg.text.unwrap_or_default(),
        //             };
        //             let result = agent.process_turn(trigger);
        //
        //             // Send response back
        //             if let ActionResult::Response(text) = result {
        //                 self.send_message(&msg.chat.id.to_string(), &text).await?;
        //             }
        //         }
        //     }
        //
        //     embassy_time::Timer::after(Duration::from_secs(1)).await;
        // }

        self.running = false;
        Ok(())
    }

    /// Send a text message to a Telegram chat
    pub async fn send_message(&self, chat_id: &str, text: &str) -> Result<(), &'static str> {
        let _url = format!(
            "https://api.telegram.org/bot{}/sendMessage?chat_id={}&text={}",
            self.token, chat_id, text
        );
        // POST the URL via HTTPS client
        Ok(())
    }

    /// Stop the bot
    pub fn stop(&mut self) {
        self.running = false;
    }
}
