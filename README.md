# Open Graph for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/open-graph-for-laravel-rust.svg)](https://crates.io/crates/open-graph-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/open-graph-for-laravel-rust)](https://docs.rs/open-graph-for-laravel-rust)
[![tests](https://github.com/swissrust/open-graph-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/open-graph-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Link previews for [Laravel for Rust](https://github.com/laravel/rust-framework) applications. When a person pastes a link, show what is behind it: the page's title, description, and image, as the page declares them in its [Open Graph](https://ogp.me) data.

A bare address in a chat message, a comment, or a list of bookmarks says little. A card with a picture, a title, and a sentence says what the link is before anyone follows it. One call fetches the page and reads the card:

```rust
let preview = open_graph::fetch("https://github.com/laravel/framework").await?;

preview.title;       // Some("GitHub - laravel/framework: Laravel is a web application framework with expressive, elegant syntax.")
preview.description; // Some("Laravel is a web application framework with expressive, elegant syntax. - laravel/framework")
preview.image;       // Some("https://opengraph.githubassets.com/…/laravel/framework")
preview.site_name;   // Some("GitHub")
preview.favicon;     // Some("https://github.githubassets.com/favicons/favicon.png")
```

These are the words of GitHub's page in December 2026. A preview holds what the page declares on the day it is fetched.

A page without Open Graph data still has a preview, from its Twitter Card tags, its `<title>`, and its description. Relative addresses are made complete, and a preview is cached for 24 hours, so a link that is shown a thousand times is fetched once.

By hand, this is one request and a few lines that search the HTML, until someone pastes `http://localhost:6379/`. Most of the package is what keeps that request out of your network: see the next section.

This package reads the pages of others, to show a link. Three packages work with what pages say about themselves. Which one fits which need:

| You want to | Use |
| --- | --- |
| show a link someone pasted with its title, description, and image | [Open Graph for Laravel Rust](https://github.com/swissrust/open-graph-for-laravel-rust) |
| read what another page says it is, such as a product's price or an article's author | [JSON-LD Reader for Laravel Rust](https://github.com/swissrust/json-ld-reader-for-laravel-rust) |
| tell search engines what your own page is, such as a product with its price and rating | [JSON-LD for Laravel Rust](https://github.com/swissrust/json-ld-for-laravel-rust) |
| write the title, description, and Open Graph tags of your own pages | the framework's `laravel::head` |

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

This is what it printed in December 2026:

```text
URL          https://github.com/laravel/framework
Title        GitHub - laravel/framework: Laravel is a web application framework with expressive, elegant syntax.
Description  Laravel is a web application framework with expressive, elegant syntax. - laravel/framework
Image        https://opengraph.githubassets.com/…/laravel/framework
Site         GitHub
Type         object
Favicon      https://github.githubassets.com/favicons/favicon.png
```

A line is left out when the page doesn't declare it, as `Locale` is here. The command exits with `1` when the page declares no title, no description, and no image.

## Usage

```rust
use laravel::http::Json;
use laravel::prelude::*;
use open_graph::Preview;

#[laravel::input]
#[validate(anyone)]
pub struct Link {
    #[validate(required, url)]
    url: String,
}

pub async fn show(Valid(link): Valid<Link>) -> laravel::Result<Json<Preview>> {
    Ok(Json(open_graph::fetch(&link.url).await?))
}
```

`fetch` fails when the address is refused, can't be reached, redirects too often, doesn't answer with success, or isn't an HTML page. With `?`, the handler above answers a link that leads nowhere with a server error. A preview is never essential, so most applications show the bare link then:

```rust
let preview: Option<Preview> = open_graph::fetch(&url).await.ok();
```

A fetch takes as long as the other server does, up to five seconds. When a person posts a link, fetch its preview once and store it with the post, rather than fetching while every reader's page is built. `Preview` is `Serialize` and `Deserialize`, so it fits a JSON column.

### A preview

| Field | Read from, in this order |
| --- | --- |
| `url` | `og:url`, `<link rel="canonical">`, the address that was fetched |
| `title` | `og:title`, `twitter:title`, `<title>` |
| `description` | `og:description`, `twitter:description`, `<meta name="description">` |
| `image` | `og:image:secure_url`, `og:image`, `og:image:url`, `twitter:image`, `twitter:image:src` |
| `image_alt` | `og:image:alt`, `twitter:image:alt` |
| `site_name` | `og:site_name`, `<meta name="application-name">` |
| `kind` | `og:type`, such as `website` or `article` |
| `locale` | `og:locale`, such as `de_CH` |
| `favicon` | The first `<link>` whose `rel` names `icon`, such as `rel="icon"` or `rel="shortcut icon"` |
| `properties` | Every `og:`, `twitter:`, and `article:` property by its name in lower case, as the page wrote it. Use it for the ones without a field, such as `og:video` or `article:published_time`. When a page declares a property twice, the first one counts. |

Every field but `url` is an `Option`, and `properties` is a `BTreeMap<String, String>`. Relative addresses are resolved, so `url`, `image`, and `favicon` are always complete, and an address that isn't `http` or `https`, such as `javascript:`, is left out of them. The values in `properties` are not resolved and not checked: `properties["og:image"]` is whatever the page wrote. `preview.is_empty()` tells whether the page declared no title, no description, and no image.

**The fields are the page's words, not yours.** Escape them like any other input when you show them, which the framework's templates and React do on their own. And don't load `image` from your server without the same care: let the visitor's browser load it, or fetch it through a proxy that checks the address.

### HTML you already have

`parse` reads the same data without a request, without the cache, and without the provider. Its second argument is the address the HTML came from, which relative addresses are resolved against:

```rust
let preview = open_graph::parse(
    r#"<head>
        <title>Sauerteigbrot – Rezepte</title>
        <meta property="og:title" content="Sauerteigbrot backen &amp; geniessen">
        <meta property="og:image" content="/bilder/brot.jpg">
        <meta property="article:published_time" content="2026-11-30T08:00:00+01:00">
    </head>"#,
    "https://rezepte.example/brot",
);

preview.title; // Some("Sauerteigbrot backen & geniessen")
preview.image; // Some("https://rezepte.example/bilder/brot.jpg")
preview.url;   // "https://rezepte.example/brot"
preview.properties.get("article:published_time"); // Some("2026-11-30T08:00:00+01:00")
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

A preview is cached by the address it was asked for, without its fragment. Failures aren't cached, so a page that was down is tried again the next time.

## AI agents

With [MCP for Laravel Rust](https://github.com/swissrust/mcp-for-laravel-rust) in your application, Claude Code and other agents can use the package:

```sh
cargo add mcp-for-laravel-rust
laravel mcp:install
```

| Tool | Arguments | |
| --- | --- | --- |
| `open_graph_fetch` | `url` | Reads a page's link preview, and answers with the fields of [a preview](#a-preview) |

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `open-graph.read` for `open_graph_fetch`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all. One caller may call `open_graph_fetch` 30 times a minute.

`mcp:install` also writes a [skill](skills/open-graph/SKILL.md) that tells coding agents how to use this package.

## What it doesn't do

- **It doesn't run JavaScript.** A page that writes its tags with a script has none for this package, as for every other crawler. Sites that want previews declare them in their HTML.
- **It reads UTF-8.** Other encodings keep their ASCII characters, and lose the rest.
- **The address check is the application's, not the network's.** A name is looked up by a resolver that only hands out public addresses, so a DNS server can't answer differently for the request than for the check, and proxies from the environment (`HTTPS_PROXY` and the like) are not used, because a proxy would look the name up itself. Denying your application's outgoing traffic to private ranges at the network level is still good practice, with or without this package.
- **It doesn't limit how often a person asks.** Put the framework's rate limiting on the route that fetches previews, or your server becomes someone's crawler:

  ```rust
  use laravel::http::middleware::Throttle;

  route.post("/previews", previews::show).middleware(Throttle::per_minute(30));
  ```

## Testing your application

The package sends its requests with the framework's HTTP client, so your tests fake them like any other:

```rust
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_posted_link_gets_its_preview(app: Application) {
    let http = client::fake().with(
        "blog.example/*",
        client::response()
            .header("content-type", "text/html")
            .body(r#"<title>A post</title><meta property="og:image" content="/card.png">"#),
    );

    // Call the part of your application that fetches the preview of
    // https://blog.example/post, and assert on what it stored:
    // the title is "A post", the image is "https://blog.example/card.png".

    http.assert_sent_count(1);
}
```

The address check runs in tests too, before the fake is asked. Use host names that don't exist, such as `blog.example`. `localhost`, `127.0.0.1`, and every name that leads to your own machine are refused unless `OPEN_GRAPH_ALLOW_PRIVATE` is `true`. To test what your application does with a link it can't preview, answer with a status such as `404`, or with a `content-type` of `image/png`: both make `fetch` fail.

## License

Open Graph for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md).
