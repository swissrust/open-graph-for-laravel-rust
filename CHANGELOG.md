# Changelog

## 2.0.0

- Needs Laravel for Rust 0.2 and MCP for Laravel Rust 2. An application on Laravel for Rust 0.1 stays on version 1 of this package. Nothing else changes: no code or configuration of an application needs to be touched for this package.

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 1.1.0

- The tools for agents need an ability from callers with a token of their own: `open-graph.read` for `open_graph_fetch`. Nothing changes for `MCP_TOKEN` and for `mcp:serve`.
- One caller may call `open_graph_fetch` 30 times a minute.
- Needs MCP for Laravel Rust 1.2.

## 1.0.1

Security fixes from an audit of the package, and the first version numbered as stable.

- With `HTTPS_PROXY`, `HTTP_PROXY`, or `ALL_PROXY` set, pages were fetched through that proxy, which looked the name up itself: the resolver that only hands out public addresses was never asked. Proxies from the environment are no longer used.
- `OPEN_GRAPH_TIMEOUT_SECONDS` limits the whole fetch, redirects included. Before, it limited each wait for more of the page, so a server that sent a byte every few seconds held a fetch open for as long as it liked.
- More address ranges that lead into a network are refused: local-use NAT64 (`64:ff9b:1::/48`), Teredo, site-local addresses, the discard prefix, and `192.88.99.0/24`.

## 0.2.1

Security fixes.

- The protection against requests into your network could be passed with DNS rebinding: the name was checked, then looked up again for the connection, and a name server could answer the two differently. The HTTP client now connects only to addresses that were checked.
- More address ranges count as private: NAT64 (`64:ff9b::/96`), 6to4 (`2002::/16`), IPv4-compatible IPv6, `192.0.0.0/24`, `198.18.0.0/15`, and `240.0.0.0/4`.
- `url`, `image`, and `favicon` of a preview are only ever `http` or `https` addresses. A page that declares a `javascript:` or `data:` address no longer gets it into a preview your application may render as a link.

## 0.2.0

- Tools for AI agents through `mcp-for-laravel-rust`: `open_graph_fetch`.
- An agent skill, installed by `mcp:install`.

## 0.1.0

- The first version: `open_graph::fetch` with protection against requests into private networks, checked redirects, a size limit, and a cache; `open_graph::parse` for HTML you already have; and the `open-graph:fetch` command.
