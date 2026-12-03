---
name: open-graph
description: Fetches a web page and reads its link preview (the title, description, image, site name, and favicon from its Open Graph and Twitter Card metadata) in a Laravel for Rust application, with the open-graph-for-laravel-rust package, and refuses addresses that lead into the private network (SSRF). Use when the user asks for a link preview, a link card, to unfurl a URL, to show the title or thumbnail of a pasted link in a chat, comment, or bookmark, to read a page's og:image or meta tags, or when code fetches a URL that a user typed.
---

# Open Graph

Reach for the `open_graph` crate whenever the application shows what is behind a link that someone else chose. Never fetch such a URL with the HTTP client yourself: the request comes from inside the network, and a user can aim it at `http://localhost:6379/` or `http://169.254.169.254/`. The package checks every address and every redirect, reads only the page's head, and caches the result.

Don't use it for:

- **The Open Graph tags of the application's own pages.** That is the framework's `laravel::head` (`Head::new().title(..).og_image(..)`).
- **A product's price, an article's author, an event's date** on another page. That is `json-ld-reader-for-laravel-rust`. Writing such data for the application's own pages is `json-ld-for-laravel-rust`.
- **Downloading the image or the whole page.** `fetch` reads the head and returns addresses, not files.
- **Pages that write their tags with JavaScript.** Nothing is run.

## Core usage

`open_graph::OpenGraphServiceProvider` must be registered in `src/app.rs`, or `fetch` returns an error.

```rust
use open_graph::Preview;

let preview: Preview = open_graph::fetch("https://github.com/laravel/framework").await?;

preview.is_empty();  // true when there is no title, no description, and no image
preview.url;         // String: the canonical address, or else the one that was fetched
preview.title;       // Some("GitHub - laravel/framework: Laravel is a web application framework …")
preview.description; // Option<String>
preview.image;       // Option<String>, always a complete http(s) address
preview.image_alt;   // Option<String>
preview.site_name;   // Some("GitHub")
preview.kind;        // Option<String>: og:type, such as "article"
preview.locale;      // Option<String>, such as "de_CH"
preview.favicon;     // Option<String>
preview.properties;  // BTreeMap<String, String>: every og:, twitter:, and article: property, as the page wrote it
```

`title`, `description`, and `image` fall back from Open Graph to Twitter Card tags to `<title>` and `<meta name="description">`. README "A preview" has the order.

## Common tasks

**A link that can't be previewed is not an error.** `fetch` fails for refused addresses, unreachable pages, statuses that aren't a success, more than five redirects, and answers that aren't HTML. With `?` in a handler that is a 500. Show the bare link instead:

```rust
let preview: Option<Preview> = open_graph::fetch(&url).await.ok().filter(|preview| !preview.is_empty());
```

**Store the preview with the record.** Fetch once when the link is posted, in a queued job if the person shouldn't wait (a fetch takes up to five seconds), and keep the result. `Preview` is `Serialize` and `Deserialize`:

```rust
post.preview = open_graph::fetch(&post.url).await.ok().map(|preview| serde_json::json!(preview));
```

**A property without a field**, such as an article's date:

```rust
let published = preview.properties.get("article:published_time"); // Option<&String>
```

**HTML the application already has.** No request, no cache, no provider. The second argument is the address the HTML came from:

```rust
let preview = open_graph::parse(&html, "https://rezepte.example/brot");
```

**A route that fetches previews** needs the framework's rate limiting, such as `.middleware(Throttle::per_minute(30))`, or the server becomes someone's crawler.

## Mistakes to avoid

- `open_graph::fetch` is async and returns `laravel::Result<Preview>`. `open_graph::parse` is sync and returns a `Preview`, never an error.
- The crate is `open_graph` in code, `open-graph-for-laravel-rust` in `Cargo.toml`, and `open-graph:` in commands.
- Every field is the page's words. `url`, `image`, and `favicon` are always complete `http` or `https` addresses, but the values in `properties` are unchecked. Let the templates escape them, never mark them as safe HTML, and don't download `preview.image` on the server with the plain HTTP client: it is an address a stranger chose.
- Don't set `OPEN_GRAPH_ALLOW_PRIVATE=true` to make a failing fetch pass. It turns the protection off. It is for intranets where nobody but the owner chooses the addresses.
- Don't add a cache around `fetch`. Previews are cached for 24 hours by address, and failures aren't cached.
- The page sees a crawler's user agent with `APP_NAME` and `APP_URL`. Some sites refuse crawlers: that is a failed fetch, not a bug.

## Configuration

| Variable | Default | |
| --- | --- | --- |
| `OPEN_GRAPH_CACHE_HOURS` | `24` | `0` turns the cache off. |
| `OPEN_GRAPH_CACHE_STORE` | the default store | |
| `OPEN_GRAPH_TIMEOUT_SECONDS` | `5` | For the whole fetch, redirects included. |
| `OPEN_GRAPH_MAX_KILOBYTES` | `512` | How much of a page is read at most. |
| `OPEN_GRAPH_USER_AGENT` | `Mozilla/5.0 (compatible; APP_NAME link preview; +APP_URL)` | |
| `OPEN_GRAPH_ALLOW_PRIVATE` | `false` | |

## Testing

Requests go through the framework's HTTP client, so fake them. The address check runs before the fake: use host names that don't exist, such as `blog.example`, never `localhost` or an IP address in a private range.

```rust
let http = client::fake()
    .with(
        "blog.example/*",
        client::response()
            .header("content-type", "text/html")
            .body(r#"<title>A post</title><meta property="og:image" content="/card.png">"#),
    )
    .with("gone.example/*", 404);

// ... call the code that fetches https://blog.example/post ...
http.assert_sent_count(1);
```

`parse` needs no application: test what is read from a piece of HTML with a plain `#[test]`.

## Command and MCP tool

- `laravel open-graph:fetch https://github.com/laravel/framework` prints the preview as `Title        …` lines, and exits with `1` when the page declares nothing. Use it to see what a page offers before writing code.
- With `mcp-for-laravel-rust` registered: `open_graph_fetch` (`url`) answers with the preview as JSON. It needs the `open-graph.read` ability and allows 30 calls a minute.
