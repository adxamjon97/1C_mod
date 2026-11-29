//! Standalone binary until `onec-mod mcp` exists in apps/onec-mod.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    onec_mcp::serve_stdio().await
}
