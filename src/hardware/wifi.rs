//! WiFi Manager
//!
//! Connect to WiFi, monitor connection status, handle reconnection.

use crate::config::WifiConfig;

/// WiFi connection state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WifiState {
    Disconnected,
    Connecting,
    Connected { rssi: i8, ip: [u8; 4] },
    Error(&'static str),
}

/// WiFi manager
pub struct WifiManager {
    state: WifiState,
    config: WifiConfig,
}

impl WifiManager {
    pub fn new(config: WifiConfig) -> Self {
        Self {
            state: WifiState::Disconnected,
            config,
        }
    }

    /// Connect to the configured WiFi network
    ///
    /// On ESP32, this would initialize:
    ///   - `esp_wifi` driver
    ///   - `embassy-net` TCP/IP stack
    ///   - DHCP client
    pub async fn connect(&mut self) -> Result<(), &'static str> {
        self.state = WifiState::Connecting;

        // ═══ PLATFORM HOOK ═══
        // On ESP32 with Embassy:
        //
        // let (wifi_controller, wifi_interfaces) = esp_wifi::wifi::new(
        //     &wifi_init,
        //     peripherals.WIFI,
        // )?;
        //
        // let client_config = esp_wifi::wifi::ClientConfiguration {
        //     ssid: self.config.ssid.try_into().unwrap(),
        //     password: self.config.password.try_into().unwrap(),
        //     ..Default::default()
        // };
        //
        // let mut wifi = esp_wifi::wifi::Wifi::new(wifi_controller, wifi_interfaces);
        // wifi.set_configuration(&Configuration::Client(client_config))?;
        // wifi.start()?;
        // wifi.connect()?;
        // wifi.wait_connection().await?;
        //
        // let ip_info = wifi.sta_netif().get_ip_info()?;
        // self.state = WifiState::Connected {
        //     rssi: 0,
        //     ip: ip_info.ip.octets(),
        // };

        self.state = WifiState::Connected {
            rssi: -40,
            ip: [192, 168, 1, 100],
        };
        Ok(())
    }

    /// Disconnect from WiFi
    pub async fn disconnect(&mut self) -> Result<(), &'static str> {
        self.state = WifiState::Disconnected;
        Ok(())
    }

    /// Current WiFi state
    pub fn state(&self) -> WifiState {
        self.state
    }

    /// Whether WiFi is connected
    pub fn is_connected(&self) -> bool {
        matches!(self.state, WifiState::Connected { .. })
    }

    /// Get current RSSI if connected
    pub fn rssi(&self) -> Option<i8> {
        match self.state {
            WifiState::Connected { rssi, .. } => Some(rssi),
            _ => None,
        }
    }

    /// Get IP address if connected
    pub fn ip(&self) -> Option<[u8; 4]> {
        match self.state {
            WifiState::Connected { ip, .. } => Some(ip),
            _ => None,
        }
    }
}
