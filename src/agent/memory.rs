//! Structured Agent Memory
//!
//! Local, privacy-preserving memory for Zeus.
//! Stores key-value facts learned during conversations.
//! Persists to LittleFS across reboots.
//!
//! Inspired by Hermes Agent's cross-session memory system.

use hashbrown::HashMap;

/// Structured memory store
pub struct AgentMemory {
    /// Key-value facts
    facts: HashMap<String, MemoryEntry>,

    /// Maximum number of entries to retain
    max_entries: usize,
}

#[derive(Debug, Clone)]
pub struct MemoryEntry {
    pub value: String,
    /// Unix timestamp when this entry was created/updated
    pub updated_at: u64,
    /// Number of times this fact has been corroborated
    pub confidence: u8,
}

impl AgentMemory {
    /// Create a new empty memory store
    pub fn new() -> Self {
        Self {
            facts: HashMap::new(),
            max_entries: 100,
        }
    }

    /// Create with a custom capacity
    pub fn with_capacity(max_entries: usize) -> Self {
        Self {
            facts: HashMap::with_capacity(max_entries.min(256)),
            max_entries,
        }
    }

    /// Store a fact
    pub fn set(&mut self, key: &str, value: &str) {
        if self.facts.len() >= self.max_entries {
            // Evict the oldest entry
            if let Some(oldest) = self
                .facts
                .iter()
                .min_by_key(|(_, v)| v.updated_at)
                .map(|(k, _)| k.clone())
            {
                self.facts.remove(&oldest);
            }
        }

        let entry = self.facts.entry(key.to_string()).or_insert(MemoryEntry {
            value: value.to_string(),
            updated_at: 0,
            confidence: 0,
        });

        entry.value = value.to_string();
        entry.confidence = entry.confidence.saturating_add(1).min(10);
        // Timestamp would come from the system clock
        entry.updated_at = 0;
    }

    /// Recall a fact by key
    pub fn get(&self, key: &str) -> &str {
        self.facts
            .get(key)
            .map(|e| e.value.as_str())
            .unwrap_or("(not found)")
    }

    /// Remove a fact
    pub fn remove(&mut self, key: &str) -> bool {
        self.facts.remove(key).is_some()
    }

    /// Clear all memory
    pub fn clear(&mut self) {
        self.facts.clear();
    }

    /// Number of stored facts
    pub fn len(&self) -> usize {
        self.facts.len()
    }

    /// Whether the store is empty
    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    /// Render memory as a compact context string for LLM injection
    pub fn render_context(&self) -> String {
        if self.facts.is_empty() {
            return String::new();
        }

        let mut ctx = String::from("Relevant remembered facts:\n");
        for (key, entry) in self.facts.iter() {
            ctx.push_str(&format!(
                "- {}: {} (confidence: {}/10)\n",
                key, entry.value, entry.confidence
            ));
        }
        ctx
    }

    /// Export all facts as a JSON string (for persistence)
    pub fn export_json(&self) -> String {
        let mut s = String::from("{");
        for (i, (key, entry)) in self.facts.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                r#""{}":{{"v":"{}","t":{},"c":{}}}"#,
                key, entry.value, entry.updated_at, entry.confidence
            ));
        }
        s.push('}');
        s
    }
}

impl Default for AgentMemory {
    fn default() -> Self {
        Self::new()
    }
}
