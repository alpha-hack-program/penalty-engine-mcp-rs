use serde::{Deserialize, Deserializer, Serialize, de};
use std::env;
use std::fmt;
use once_cell::sync::Lazy;

use super::metrics::{increment_requests, increment_errors, RequestTimer};

use rmcp::{
    ServerHandler,
    handler::server::router::tool::ToolRouter,
    handler::server::wrapper::Parameters,
    model::{ServerCapabilities, ServerInfo, CallToolResult, Content},
    ErrorData as McpError,
    schemars, tool, tool_handler, tool_router
};

// PASTE STEP 1 HERE!

// PASTE STEP 2 HERE!

// PASTE STEP 3 HERE!

// PASTE STEP 4 HERE!

// PASTE STEP 5 HERE!

// PASTE STEP 6 HERE!

// PASTE STEP 7 HERE!

// PASTE STEP 8 HERE!
