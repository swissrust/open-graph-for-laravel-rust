# Open Graph for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/open-graph-for-laravel-rust.svg)](https://crates.io/crates/open-graph-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/open-graph-for-laravel-rust)](https://docs.rs/open-graph-for-laravel-rust)
[![tests](https://github.com/swissrust/open-graph-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/open-graph-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Link previews for [Laravel for Rust](https://github.com/laravel/rust-framework) applications. When a person pastes a link, show what is behind it: the page's title, description, and image, as the page declares them in its [Open Graph](https://ogp.me) data.

```rust
let preview = open_graph::fetch("https://github.com/laravel/framework").await?;

preview.title;       // Some("GitHub - laravel/framework: Laravel is a web application framework…")
preview.description; // Some("Laravel is a web application framework with expressive, elegant syntax.")
preview.image;       // Some("https://opengraph.githubassets.com/…/laravel/framework")
preview.site_name;   // Some("GitHub")
preview.favicon;     // Some("https://github.githubassets.com/favicons/favicon.png")
```

## Fetching a stranger's link is dangerous

A request your application sends comes from *inside* your network. There, databases, admin panels, and the cloud's metadata service answer without asking who is calling. Whoever may type a link into your application may aim it at them:

```text
http://169.254.169.254/latest/meta-data/iam/security-credentials/
http://localhost:6379/
https://harmless.example/redirect   →   http://10.0.0.5/admin
```

This is server-side request forgery, and it is what the package is built around:

- **Private addresses are refused.** An address is only fetched when every IP address its host resolves to is public. Loopback, private, link-local, and carrier-grade NAT ranges are refused, in IPv4 and IPv6, however the address is spelled (`http://2130706433/` is `127.0.0.1`).
- **Redirects are checked.** They are followed one at a time, at most five, and each target passes the same check before it is fetched.
- **Only `http` and `https`**, and no addresses that carry a user name or a password.
- **Reading stops after the head.** The preview is in the page's `<head>`, so the rest is never downloaded. A page that never ends its head is cut off at 512 KB, and one that takes longer than five seconds is given up on.
- **Only HTML is read.** An address that answers with an image or a download is an error, not a gigabyte in memory.

## Installation

```shell
cargo add open-graph-for-laravel-rust
```

Register the provider in `src/app.rs`:

```rust
Application::configure().with_providers(|providers| {
    providers.add(open_graph::OpenGraphServiceProvider);
});
```

Try it:

```shell
laravel open-graph:fetch https://github.com/laravel/framework
```

## Usage

```rust
use laravel::http::Json;
use open_graph::Preview;

async fn show(Valid(link): Valid<Link>) -> laravel::Result<Json<Preview>> {
    Ok(Json(open_graph::fetch(&link.url).await?))
}
```

`fetch` fails when the address is refused, can't be reached, redirects too often, doesn't answer with success, or isn't an HTML page. A preview is never essential, so most applications show the bare link then:

```rust
let preview = open_graph::fetch(&url).await.ok();
```

### A preview

| Field | Read from, in this order |
| --- | --- |
| `url` | `og:url`, `<link rel="canonical">`, the address that was fetched |
| `title` | `og:title`, `twitter:title`, `<title>` |
| `description` | `og:description`, `twitter:description`, `<meta name="description">` |
| `image` | `og:image:secure_url`, `og:image`, `twitter:image` |
| `image_alt` | `og:image:alt`, `twitter:image:alt` |
| `site_name` | `og:site_name`, `<meta name="application-name">` |
| `kind` | `og:type`, such as `website` or `article` |
| `locale` | `og:locale`, such as `de_CH` |
| `favicon` | `<link rel="icon">` |
| `properties` | Every `og:`, `twitter:`, and `article:` property by its name, for the ones without a field, such as `og:video` or `article:published_time`. |

Relative addresses are resolved, so `image` and `favicon` are always complete. `preview.is_empty()` tells whether the page said nothing a preview could show.

**The fields are the page's words, not yours.** Escape them like any other input when you show them, which the framework's templates and React do on their own. And don't load `image` from your server without the same care: let the visitor's browser load it, or fetch it through a proxy that checks the address.

### HTML you already have

`parse` reads the same data without a request:

```rust
let preview = open_graph::parse(&html, "https://example.com/blog/post");
```

## Configuration

| Variable | Default | What it does |
| --- | --- | --- |
| `OPEN_GRAPH_CACHE_HOURS` | `24` | How long a preview is cached. `0` turns the cache off. |
| `OPEN_GRAPH_CACHE_STORE` | the default store | The cache store that holds the previews. |
| `OPEN_GRAPH_TIMEOUT_SECONDS` | `5` | How long a page may take to answer. |
| `OPEN_GRAPH_MAX_KILOBYTES` | `512` | How much of a page is read at most. |
| `OPEN_GRAPH_USER_AGENT` | `Mozilla/5.0 (compatible; APP_NAME link preview; +APP_URL)` | What pages see. |
| `OPEN_GRAPH_ALLOW_PRIVATE` | `false` | Whether private addresses may be fetched. Only for applications where nobody but you chooses the addresses. |

Failures aren't cached, so a page that was down is tried again the next time.

## AI agents

With [MCP for Laravel Rust](https://github.com/swissrust/mcp-for-laravel-rust) in your application, Claude Code and other agents can use the package:

```sh
cargo add mcp-for-laravel-rust
laravel mcp:install
```

| Tool | |
| --- | --- |
| `open_graph_fetch` | Reads a page's link preview |

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `open-graph.read` for `open_graph_fetch`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all. One caller may call `open_graph_fetch` 30 times a minute.

`mcp:install` also writes a [skill](skills/open-graph/SKILL.md) that tells coding agents how to use this package.

## What it doesn't do

- **It doesn't run JavaScript.** A page that writes its tags with a script has none for this package, as for every other crawler. Sites that want previews declare them in their HTML.
- **It reads UTF-8.** Other encodings keep their ASCII characters, and lose the rest.
- **The address check is the application's, not the network's.** A name is looked up by a resolver that only hands out public addresses, so a DNS server can't answer differently for the request than for the check, and proxies from the environment (`HTTPS_PROXY` and the like) are not used, because a proxy would look the name up itself. Denying your application's outgoing traffic to private ranges at the network level is still good practice, with or without this package.
- **It doesn't limit how often a person asks.** Put the framework's rate limiting on the route that fetches previews, or your server becomes someone's crawler.

## Testing your application

The package sends its requests with the framework's HTTP client, so your tests fake them like any other:

```rust
let http = client::fake().with(
    "blog.example/*",
    client::response()
        .header("content-type", "text/html")
        .body(r#"<meta property="og:title" content="A post">"#),
);
```

## License

Open Graph for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md).
