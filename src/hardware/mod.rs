//! Hardware Abstraction Layer
//!
//! Platform-specific hardware drivers for ESP32-S3 peripherals.
//! Each module wraps the underlying HAL in a portable API.
//!
//! Supported boards (via feature flags):
//!   - `board-m5stack-core-s3`: M5Stack CoreS3 (ILI9341 LCD, I2S audio)
//!   - `board-esp32-s3-box`: ESP32-S3-BOX (ST7789 LCD, ES8311 codec)

pub mod display;
pub mod audio;
pub mod wifi;
pub mod storage;
pub mod sensors;
