# Changelog

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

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
