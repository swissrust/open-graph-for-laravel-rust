use laravel::foundation::ApplicationBuilder;
use laravel::http::client::reqwest::Url;
use laravel::http::{Json, Request, client};
use laravel::testing::prelude::*;
use open_graph::{OpenGraphServiceProvider, Preview};

const PAGE: &str = r#"<!doctype html>
<html lang="de">
<head>
    <meta charset="utf-8">
    <title>Sauerteigbrot &ndash; Rezepte</title>
    <meta name="description" content="Das Rezept in Kürze.">
    <meta property="og:title" content="Sauerteigbrot backen &amp; geniessen">
    <meta property="og:description" content="In drei Tagen zum eigenen Brot.">
    <meta property="og:image" content="/bilder/brot.jpg">
    <meta property="og:image:alt" content="Ein Laib Brot">
    <meta property="og:site_name" content="Rezepte">
    <meta property="og:type" content="article">
    <meta property="og:locale" content="de_CH">
    <meta property="article:published_time" content="2026-11-30T08:00:00+01:00">
    <link rel="shortcut icon" href="favicon.png">
    <link rel="canonical" href="https://rezepte.example/brot/sauerteig">
</head>
<body><h1>Sauerteigbrot</h1></body>
</html>"#;

fn configure(envs: &[(&'static str, &'static str)]) -> ApplicationBuilder {
    let mut all = vec![
        (
            "APP_KEY",
            "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        ),
        ("APP_NAME", "Shop"),
        ("APP_URL", "https://shop.example"),
    ];
    all.extend_from_slice(envs);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(all)
        .with_providers(|providers| {
            providers.add(OpenGraphServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/preview", preview);
            });
        })
}

fn create() -> Application {
    configure(&[]).create()
}

fn reading_one_kilobyte() -> Application {
    configure(&[("OPEN_GRAPH_MAX_KILOBYTES", "1")]).create()
}

fn on_an_intranet() -> Application {
    configure(&[("OPEN_GRAPH_ALLOW_PRIVATE", "true")]).create()
}

async fn preview(request: Request) -> laravel::Result<Json<Preview>> {
    let query = Url::parse(&format!(
        "http://localhost/?{}",
        request.uri().query().unwrap_or_default()
    ))?;
    let url = query
        .query_pairs()
        .find_map(|(name, value)| (name == "url").then(|| value.into_owned()))
        .unwrap_or_default();

    Ok(Json(open_graph::fetch(&url).await?))
}

fn html(body: &str) -> client::FakeResponse {
    client::response()
        .header("content-type", "text/html; charset=utf-8")
        .body(body.to_owned())
}

fn redirect_to(target: &str) -> client::FakeResponse {
    client::response().status(302).header("location", target)
}

#[laravel::test(app = create)]
async fn a_page_becomes_a_preview(app: Application) {
    let http = client::fake().with("rezepte.example/brot", html(PAGE));

    let preview = app
        .get("/preview?url=https://rezepte.example/brot%23zutaten")
        .await
        .assert_ok()
        .json();

    assert_eq!(preview["title"], "Sauerteigbrot backen & geniessen");
    assert_eq!(preview["description"], "In drei Tagen zum eigenen Brot.");
    assert_eq!(preview["image"], "https://rezepte.example/bilder/brot.jpg");
    assert_eq!(preview["image_alt"], "Ein Laib Brot");
    assert_eq!(preview["site_name"], "Rezepte");
    assert_eq!(preview["kind"], "article");
    assert_eq!(preview["locale"], "de_CH");
    assert_eq!(preview["favicon"], "https://rezepte.example/favicon.png");
    assert_eq!(preview["url"], "https://rezepte.example/brot/sauerteig");
    assert_eq!(
        preview["properties"]["article:published_time"],
        "2026-11-30T08:00:00+01:00"
    );

    http.assert_sent(|request| {
        request.url() == "https://rezepte.example/brot"
            && request.has_header(
                "user-agent",
                "Mozilla/5.0 (compatible; Shop link preview; +https://shop.example)",
            )
    });
}

#[laravel::test(app = create)]
async fn a_page_without_open_graph_data_still_has_a_title_and_a_description(app: Application) {
    let _http = client::fake().with(
        "blog.example/*",
        html(
            r#"<title>Ein Blog</title>
               <meta name="description" content="Notizen.">
               <meta name="twitter:image" content="https://cdn.example/karte.png">"#,
        ),
    );

    let preview = app
        .get("/preview?url=https://blog.example/post")
        .await
        .assert_ok()
        .json();

    assert_eq!(preview["title"], "Ein Blog");
    assert_eq!(preview["description"], "Notizen.");
    assert_eq!(preview["image"], "https://cdn.example/karte.png");
    assert_eq!(preview["url"], "https://blog.example/post");
    assert!(preview["site_name"].is_null());
}

#[laravel::test(app = create)]
async fn a_preview_is_cached_and_fetched_once(app: Application) {
    let http = client::fake().with("rezepte.example/*", html(PAGE));

    app.get("/preview?url=https://rezepte.example/brot")
        .await
        .assert_ok();
    app.get("/preview?url=https://rezepte.example/brot")
        .await
        .assert_ok();

    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn redirects_are_followed_to_the_page(app: Application) {
    let http = client::fake()
        .with(
            "kurz.example/b",
            redirect_to("https://rezepte.example/weiter"),
        )
        .with("rezepte.example/weiter", redirect_to("/brot"))
        .with("rezepte.example/brot", html(PAGE));

    let preview = app
        .get("/preview?url=https://kurz.example/b")
        .await
        .assert_ok()
        .json();

    assert_eq!(preview["title"], "Sauerteigbrot backen & geniessen");
    http.assert_sent_count(3);
}

#[laravel::test(app = create)]
async fn addresses_inside_the_network_are_never_fetched(app: Application) {
    let http = client::fake().with("*", html(PAGE));

    for url in [
        "http://127.0.0.1/admin",
        "http://localhost:8080/",
        "http://10.0.0.5/",
        "http://192.168.1.1/",
        "http://169.254.169.254/latest/meta-data/",
        "http://[::1]/",
        "http://[::ffff:127.0.0.1]/",
        "http://2130706433/",
        "http://user:secret@rezepte.example/",
        "ftp://rezepte.example/file",
        "file:///etc/passwd",
        "not an address",
    ] {
        let path = format!(
            "/preview?url={}",
            url.replace(' ', "%20")
                .replace('[', "%5B")
                .replace(']', "%5D")
        );
        app.get(path).await.assert_server_error();
    }

    http.assert_nothing_sent();
}

#[laravel::test(app = create)]
async fn a_redirect_into_the_network_is_not_followed(app: Application) {
    let http = client::fake()
        .with(
            "kurz.example/*",
            redirect_to("http://169.254.169.254/latest/meta-data/"),
        )
        .with("*", html(PAGE));

    app.get("/preview?url=https://kurz.example/x")
        .await
        .assert_server_error();

    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn a_redirect_loop_ends(app: Application) {
    let http = client::fake().with("kurz.example/*", redirect_to("https://kurz.example/again"));

    app.get("/preview?url=https://kurz.example/x")
        .await
        .assert_server_error();

    http.assert_sent_count(6);
}

#[laravel::test(app = create)]
async fn what_is_not_a_page_is_an_error(app: Application) {
    let _http = client::fake()
        .with(
            "cdn.example/*",
            client::response()
                .header("content-type", "image/png")
                .body("PNG"),
        )
        .with("gone.example/*", 404);

    app.get("/preview?url=https://cdn.example/bild.png")
        .await
        .assert_server_error();
    app.get("/preview?url=https://gone.example/seite")
        .await
        .assert_server_error();
}

#[laravel::test(app = reading_one_kilobyte)]
async fn reading_stops_at_the_limit(app: Application) {
    let late = format!(
        "<title>Früh</title>\n{}\n<meta property=\"og:description\" content=\"Zu spät\">",
        "<!-- padding -->\n".repeat(200)
    );
    let _http = client::fake().with("lang.example/*", html(&late));

    let preview = app
        .get("/preview?url=https://lang.example/seite")
        .await
        .assert_ok()
        .json();

    assert_eq!(preview["title"], "Früh");
    assert!(preview["description"].is_null());
}

#[laravel::test(app = on_an_intranet)]
async fn private_addresses_may_be_allowed_on_purpose(app: Application) {
    let _http = client::fake().with("10.0.0.5/wiki", html("<title>Wiki</title>"));

    let preview = app
        .get("/preview?url=http://10.0.0.5/wiki")
        .await
        .assert_ok()
        .json();

    assert_eq!(preview["title"], "Wiki");
}

#[laravel::test(app = create)]
async fn the_command_shows_a_preview(app: Application) {
    let _http = client::fake().with("rezepte.example/*", html(PAGE));

    app.command("open-graph:fetch https://rezepte.example/brot")
        .await
        .assert_successful()
        .assert_output_contains("Title        Sauerteigbrot backen & geniessen")
        .assert_output_contains("Image        https://rezepte.example/bilder/brot.jpg");
}

#[test]
fn only_web_addresses_are_kept_from_a_page() {
    let preview = open_graph::parse(
        r#"<head>
            <meta property="og:url" content="javascript:alert(1)">
            <meta property="og:image" content="data:text/html,<script>alert(1)</script>">
            <link rel="icon" href="JavaScript:alert(1)">
            <meta property="og:title" content="A page">
        </head>"#,
        "https://example.com/page",
    );

    assert_eq!(preview.url, "https://example.com/page");
    assert_eq!(preview.image, None);
    assert_eq!(preview.favicon, None);
    assert_eq!(preview.title.as_deref(), Some("A page"));
}
