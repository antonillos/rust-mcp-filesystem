use rust_mcp_sdk::macros::{JsonSchema, mcp_tool};
use rust_mcp_sdk::schema::{CallToolResult, TextContent, schema_utils::CallToolError};

use crate::fs_service::FileSystemService;

#[mcp_tool(
    name = "runtime_identity",
    title = "Runtime identity",
    description = "Return the running server build identity.",
    destructive_hint = false,
    idempotent_hint = true,
    open_world_hint = false,
    read_only_hint = true
)]
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, JsonSchema)]
pub struct RuntimeIdentity {}

impl RuntimeIdentity {
    pub async fn run_tool(
        _: Self,
        _: &FileSystemService,
    ) -> std::result::Result<CallToolResult, CallToolError> {
        let identity = serde_json::json!({
            "runtimeIdentity": {
                "version": env!("CARGO_PKG_VERSION"),
                "revision": option_env!("RUNTIME_REVISION"),
                "skillsFingerprint": null,
                "capabilitiesVersion": 1
            }
        });
        Ok(CallToolResult::text_content(vec![TextContent::from(
            identity.to_string(),
        )]))
    }
}
