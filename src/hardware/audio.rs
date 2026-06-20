//! Audio Subsystem
//!
//! I2S microphone input + speaker output.
//!
//! ESP32-S3-BOX: ES8311 codec over I2S
//! M5Stack CoreS3: built-in MEMS mic + speaker via I2S

/// Audio subsystem abstraction
pub struct Audio {
    /// Whether the audio subsystem is initialized
    initialized: bool,
    /// Current volume level (0-100)
    volume: u8,
    /// Current microphone gain (0-100)
    mic_gain: u8,
}

impl Audio {
    pub fn new() -> Self {
        Self {
            initialized: false,
            volume: 70,
            mic_gain: 50,
        }
    }

    /// Initialize I2S peripherals
    pub fn init(&mut self) -> Result<(), &'static str> {
        // Platform-specific I2S init goes here.
        //
        // Example for ESP32-S3-BOX with ES8311:
        //   let i2s = I2sDriver::new(
        //       peripherals.i2s0,
        //       // ... pin config
        //   )?;
        //   let codec = Es8311::new(i2c, 0x18)?;
        //   codec.init()?;

        self.initialized = true;
        Ok(())
    }

    /// Set speaker volume
    pub fn set_volume(&mut self, level: u8) {
        self.volume = level.min(100);
    }

    /// Set microphone gain
    pub fn set_mic_gain(&mut self, gain: u8) {
        self.mic_gain = gain.min(100);
    }

    /// Record audio from the microphone (blocking)
    ///
    /// Returns raw PCM samples.
    /// Actual recording uses I2S DMA — this is a placeholder.
    pub fn record(&self, _duration_ms: u32) -> Result<Vec<i16>, &'static str> {
        if !self.initialized {
            return Err("Audio not initialized");
        }
        // I2S read loop would go here
        Ok(Vec::new())
    }

    /// Play audio through the speaker
    ///
    /// On ESP32, this would stream PCM data through I2S.
    /// For TTS, the text is first converted to speech
    /// (via Edge TTS or a local engine), then played here.
    pub fn play(&self, _samples: &[i16]) -> Result<(), &'static str> {
        if !self.initialized {
            return Err("Audio not initialized");
        }
        // I2S write loop would go here
        Ok(())
    }

    /// Simple beep / notification sound
    pub fn beep(&self) -> Result<(), &'static str> {
        // Generate a short square wave
        self.play(&[])
    }
}

impl Default for Audio {
    fn default() -> Self {
        Self::new()
    }
}
