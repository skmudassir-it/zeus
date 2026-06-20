//! Sensor Interface
//!
//! Onboard sensors: temperature, humidity, light, motion (PIR), touch.

/// Sensor reading
#[derive(Debug, Clone)]
pub enum SensorReading {
    Temperature(f32),    // Celsius
    Humidity(f32),       // %
    Light(u16),          // Lux
    Motion(bool),        // PIR triggered
    Touch(bool),         // Touch panel
    Button { id: u8, pressed: bool },
}

/// Sensor subsystem
pub struct Sensors {
    /// Whether sensors are initialized
    initialized: bool,
}

impl Sensors {
    pub fn new() -> Self {
        Self { initialized: false }
    }

    /// Initialize I2C bus and sensor peripherals
    pub fn init(&mut self) -> Result<(), &'static str> {
        // ═══ PLATFORM HOOK ═══
        // I2C init + sensor drivers:
        // - BME280 / SHT30 for temp/humidity
        // - BH1750 / VEML7700 for ambient light
        // - PIR on GPIO interrupt
        // - Touch via capacitive GPIO

        self.initialized = true;
        Ok(())
    }

    /// Read a specific sensor by name
    pub fn read(&self, sensor: &str) -> Option<SensorReading> {
        if !self.initialized {
            return None;
        }

        match sensor {
            "temperature" => Some(SensorReading::Temperature(24.5)),
            "humidity" => Some(SensorReading::Humidity(62.0)),
            "light" => Some(SensorReading::Light(350)),
            "motion" => Some(SensorReading::Motion(false)),
            _ => None,
        }
    }

    /// Read all available sensors
    pub fn read_all(&self) -> Vec<SensorReading> {
        if !self.initialized {
            return Vec::new();
        }
        vec![
            SensorReading::Temperature(24.5),
            SensorReading::Humidity(62.0),
            SensorReading::Light(350),
        ]
    }
}

impl Default for Sensors {
    fn default() -> Self {
        Self::new()
    }
}
