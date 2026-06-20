//! MCP (Model Context Protocol) — Server & Client
//!
//! Zeus implements MCP to expose its tools and resources to other AI agents,
//! and can connect to upstream MCP servers for extended capabilities.
//!
//! MCP Spec: https://modelcontextprotocol.io/

use crate::llm::ToolDef;

/// MCP Server — exposes Zeus tools to other agents over TCP
pub struct McpServer {
    port: u16,
    running: bool,
    /// Tool definitions to advertise
    tools: Vec<ToolDef>,
}

impl McpServer {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            running: false,
            tools: Vec::new(),
        }
    }

    /// Register tools to expose via MCP
    pub fn register_tools(&mut self, tools: Vec<ToolDef>) {
        self.tools = tools;
    }

    /// Start the MCP server
    ///
    /// Listens on TCP port, accepts JSON-RPC requests.
    /// Protocol: https://spec.modelcontextprotocol.io/
    pub async fn start(&mut self) -> Result<(), &'static str> {
        self.running = true;

        // ═══ PLATFORM HOOK ═══
        // On ESP32 with embassy-net:
        //
        // let mut rx_buffer = [0; 4096];
        // let mut tx_buffer = [0; 4096];
        // let socket = TcpSocket::new(stack, &mut rx_buffer, &mut tx_buffer);
        // socket.bind(self.port)?;
        // socket.listen()?;
        //
        // loop {
        //     let (mut client, addr) = socket.accept().await?;
        //     // Read JSON-RPC request, dispatch, respond
        // }

        Ok(())
    }

    /// Stop the MCP server
    pub fn stop(&mut self) {
        self.running = false;
    }
}

/// MCP Client — connects to upstream MCP servers for extended tools
pub struct McpClient {
    servers: Vec<String>,
}

impl McpClient {
    pub fn new(servers: Vec<String>) -> Self {
        Self { servers }
    }

    /// Connect to all configured upstream servers and fetch their tools
    pub async fn discover_tools(&self) -> Result<Vec<ToolDef>, &'static str> {
        // Fetch tools/list from each upstream server
        Ok(Vec::new())
    }
}
