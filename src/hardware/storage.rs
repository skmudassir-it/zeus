//! Storage Subsystem
//!
//! Manages persistent storage on the LittleFS partition.
//! Stores configuration, agent memory, and logs.

/// Storage manager wrapping LittleFS operations
pub struct Storage {
    /// Whether the filesystem is mounted
    mounted: bool,
}

impl Storage {
    pub fn new() -> Self {
        Self { mounted: false }
    }

    /// Mount the LittleFS partition
    ///
    /// On ESP32, LittleFS is typically on a dedicated partition
    /// defined in `partitions.csv`.
    pub fn mount(&mut self) -> Result<(), &'static str> {
        // ═══ PLATFORM HOOK ═══
        // let mut ls = LittleFs::new();
        // ls.mount(esp_idf_hal::storage::FlashStorage::new(
        //     esp_idf_sys::esp_partition_find_first(
        //         esp_idf_sys::ESP_PARTITION_TYPE_DATA,
        //         esp_idf_sys::ESP_PARTITION_SUBTYPE_ANY,
        //         c"storage".as_ptr(),
        //     ),
        // ))?;

        self.mounted = true;
        Ok(())
    }

    /// Read a file from storage
    pub fn read_file(&self, path: &str) -> Result<String, &'static str> {
        if !self.mounted {
            return Err("Storage not mounted");
        }
        // littlefs2::fs::Filesystem::read(path)
        Err("Not implemented — needs LittleFS HAL")
    }

    /// Write a file to storage
    pub fn write_file(&self, path: &str, data: &str) -> Result<(), &'static str> {
        if !self.mounted {
            return Err("Storage not mounted");
        }
        Ok(())
    }

    /// Check if a file exists
    pub fn exists(&self, path: &str) -> bool {
        if !self.mounted {
            return false;
        }
        false
    }

    /// List files in a directory
    pub fn list_dir(&self, _path: &str) -> Result<Vec<String>, &'static str> {
        if !self.mounted {
            return Err("Storage not mounted");
        }
        Ok(Vec::new())
    }
}

impl Default for Storage {
    fn default() -> Self {
        Self::new()
    }
}
