//! What AI agents can do with the package, through the application's MCP server.

use mcp::Tool;
use serde_json::json;

pub(crate) fn register() {
    mcp::register(
        Tool::new(
            "open_graph_fetch",
            "Reads how a public web page presents itself when it is shared: its title, description, image, site \
             name, and its other Open Graph and Twitter Card properties. Addresses inside of private networks are refused.",
        )
        .text("url", "The page's address, with `https://`.")
        .requires("open-graph.read")
        .limit(30, std::time::Duration::from_secs(60))
        .handle(|arguments| async move {
            let url = arguments["url"].as_str().unwrap_or_default();
            let preview = crate::fetch(url).await.map_err(|error| error.to_string())?;

            Ok(json!(preview))
        }),
    );
}
