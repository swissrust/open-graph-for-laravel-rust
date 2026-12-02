use laravel::http::client;
use laravel::testing::prelude::*;
use open_graph::OpenGraphServiceProvider;
use serde_json::{Value, json};

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("OPEN_GRAPH_ALLOW_PRIVATE", "true"),
            ("MCP_TOKEN", "agent-agent-agent-agent-agent-agent"),
        ])
        .with_providers(|providers| {
            providers.add(OpenGraphServiceProvider);
            providers.add(mcp::McpServiceProvider);
        })
        .create()
}

#[laravel::test(app = create)]
async fn an_agent_reads_a_page_s_preview(app: Application) {
    let _http = client::fake().with(
        "agents.example/*",
        client::response()
            .header("content-type", "text/html; charset=utf-8")
            .body(r#"<head><meta property="og:title" content="A page"><meta property="og:image" content="/a.png"></head>"#.to_owned()),
    );

    let answer: Value = app
        .post("/api/mcp")
        .header("authorization", "Bearer agent-agent-agent-agent-agent-agent")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "open_graph_fetch", "arguments": { "url": "https://agents.example/page" } } }))
        .await
        .assert_ok()
        .json();

    assert_eq!(answer["result"]["isError"], false);
    assert_eq!(answer["result"]["structuredContent"]["title"], "A page");
    assert_eq!(
        answer["result"]["structuredContent"]["image"],
        "https://agents.example/a.png"
    );
}

#[laravel::test(app = create)]
async fn the_skill_is_offered(_app: Application) {
    assert!(
        mcp::skills()
            .iter()
            .any(|(name, contents)| name == "open-graph" && contents.contains("open_graph::fetch"))
    );
}
