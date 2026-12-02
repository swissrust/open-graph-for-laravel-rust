//! Link previews for [Laravel for Rust](https://github.com/laravel/rust-framework) applications.
//!
//! When a person pastes a link, show what is behind it: the page's title, description, and
//! image, as the page itself declares them in its [Open Graph](https://ogp.me) data.
//!
//! ```no_run
//! # async fn example() -> laravel::Result<()> {
//! let preview = open_graph::fetch("https://github.com/laravel/rust-framework").await?;
//!
//! preview.title;       // Some("laravel/rust-framework")
//! preview.description; // Some("…")
//! preview.image;       // Some("https://opengraph.githubassets.com/…")
//! # Ok(())
//! # }
//! ```
//!
//! Fetching an address that a stranger typed is dangerous: the request comes from inside your
//! network. [`fetch`] refuses addresses that lead into it, follows redirects only as far as they
//! stay outside, stops reading after the page's head, and caches what it found.
//!
//! # Getting started
//!
//! Register [`OpenGraphServiceProvider`] in `src/app.rs`:
//!
//! ```no_run
//! use laravel::Application;
//!
//! Application::configure().with_providers(|providers| {
//!     providers.add(open_graph::OpenGraphServiceProvider);
//! });
//! ```
//!
//! # Without a request
//!
//! [`parse`] reads the same data from HTML you already have.

#![warn(missing_docs)]

mod commands;
mod config;
mod fetcher;
mod guard;
mod html;
mod preview;
mod provider;
mod tools;

pub use config::OpenGraphConfig;
pub use preview::{Preview, parse};
pub use provider::OpenGraphServiceProvider;

/// Fetches a page and reads its preview.
///
/// # Errors
///
/// Fails when the address isn't an `http` or `https` address, leads into a private network,
/// can't be reached, redirects too often, doesn't answer with success, or isn't an HTML page.
/// Also fails when [`OpenGraphServiceProvider`] isn't registered.
pub async fn fetch(url: &str) -> laravel::Result<Preview> {
    laravel::container::resolve::<fetcher::Fetcher>()
        .await?
        .fetch(url)
        .await
}
