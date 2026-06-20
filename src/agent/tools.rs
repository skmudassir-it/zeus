//! Tool Registry and Dispatch
//!
//! Dynamic registration and dispatch of agent tools.
//! Tools can be added at compile time or via MCP at runtime.

use hashbrown::HashMap;
use crate::llm::ToolDef;

/// A callable tool function
pub type ToolFn = fn(args: &str) -> ToolResult;

/// Result of executing a tool
#[derive(Debug, Clone)]
pub struct ToolResult {
    pub success: bool,
    pub data: String,
}

/// Registry of available tools
pub struct ToolRegistry {
    tools: HashMap<String, RegisteredTool>,
}

struct RegisteredTool {
    definition: ToolDef,
    handler: ToolFn,
}

impl ToolRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    /// Register a tool
    pub fn register(&mut self, def: ToolDef, handler: ToolFn) {
        let name = def.function.name.clone();
        self.tools.insert(name, RegisteredTool {
            definition: def,
            handler,
        });
    }

    /// Dispatch a tool call
    pub fn dispatch(&self, name: &str, args: &str) -> Option<ToolResult> {
        self.tools.get(name).map(|t| (t.handler)(args))
    }

    /// Get all tool definitions (for LLM tool-calling)
    pub fn definitions(&self) -> Vec<ToolDef> {
        self.tools.values().map(|t| t.definition.clone()).collect()
    }

    /// Number of registered tools
    pub fn len(&self) -> usize {
        self.tools.len()
    }

    /// Whether registry is empty
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }

    /// Check if a tool exists
    pub fn has(&self, name: &str) -> bool {
        self.tools.contains_key(name)
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
