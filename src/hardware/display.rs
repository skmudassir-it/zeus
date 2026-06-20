//! Display Driver
//!
//! Abstract display interface.
//! Board-specific implementation is selected via feature flags.
//!
//! M5Stack CoreS3: ILI9341 over SPI, 320x240
//! ESP32-S3-BOX:   ST7789 over SPI, 320x240

/// Display dimensions
pub struct DisplayInfo {
    pub width: u16,
    pub height: u16,
}

/// What the display is currently showing
pub enum DisplayState {
    /// Idle splash / logo
    Idle,
    /// Showing received message
    MessageReceived { from: String },
    /// Showing response being generated
    Thinking,
    /// Showing response text
    Text { content: String },
    /// Error state
    Error { code: String },
}

/// Display abstraction trait
pub trait Display {
    /// Initialize the display hardware
    fn init(&mut self) -> Result<(), &'static str>;

    /// Get display dimensions
    fn info(&self) -> DisplayInfo;

    /// Set backlight brightness (0-255)
    fn set_brightness(&mut self, level: u8);

    /// Clear the display
    fn clear(&mut self);

    /// Show text with optional size
    fn show_text(&mut self, text: &str, size: TextSize);

    /// Show a status line at the bottom
    fn show_status(&mut self, status: &str);

    /// Refresh the display buffer
    fn flush(&mut self);
}

#[derive(Debug, Clone, Copy)]
pub enum TextSize {
    Small,
    Medium,
    Large,
}

// ═══════════════════════════════════════════════════════════
// The actual SPI/LCD initialization is platform-specific.
// On ESP32, this would use `esp-idf-hal` SPI drivers.
//
// Example for M5Stack CoreS3:
//   use esp_idf_hal::spi::*;
//   use ili9341::{Ili9341, DisplaySize240x320};
//
// For now, the HAL integration is documented — the traits above
// define the contract. Board implementations live under boards/.
// ═══════════════════════════════════════════════════════════
