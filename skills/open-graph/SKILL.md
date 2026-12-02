---
name: open-graph
description: Reads the link preview of a web page (Open Graph and Twitter Card metadata: title, description, image) in a Laravel for Rust application, with the open-graph-for-laravel-rust package. Use when showing a preview of a link a user pasted, or when reading a page's metadata.
---

# Open Graph

Use the `open_graph` crate. Never fetch a URL a user gave you with the HTTP client yourself: that lets them reach your internal network (SSRF). The package checks every address and every redirect.

```rust
let preview = open_graph::fetch("https://example.com/article").await?;

preview.title;        // Option<String>
preview.description;  // Option<String>
preview.image;        // Option<String>, an absolute URL
preview.site_name;    // Option<String>
preview.favicon;      // Option<String>
preview.properties;   // every `og:` and `twitter:` property, by name

let preview = open_graph::parse(html, "https://example.com/article"); // when you have the HTML already
```

- `fetch` fails for addresses in private networks, for pages that can't be reached, and for answers that aren't HTML. Treat a failure as "no preview", not as an error page.
- Previews are cached for `OPEN_GRAPH_CACHE_HOURS`. Fetch in a queued job when a user posts a link, and store the preview with the post.
- The texts and the image URL come from a stranger's page. Escape them, and don't embed the image without thinking about what it tells that server about your visitors.
- `OPEN_GRAPH_ALLOW_PRIVATE=true` is for tests and intranets only.

## Testing

```rust
let _http = client::fake().with("example.com/*", client::response().header("content-type", "text/html").body(html.to_owned()));
```

## Agents

With `mcp-for-laravel-rust` registered, agents get `open_graph_fetch`.
