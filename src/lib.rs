//! BundID-Verzeichnis: an unofficial, bilingual (German / English) directory of German online services where you can
//! log in with BundID.  A Nyx app: plain HTML pages, no JavaScript, no tracker.

use std::sync::Arc;

use nyx::axum::{
    http::{header, HeaderValue},
    middleware::{self, Next},
    response::Response,
    routing::get,
    Router,
};
use nyx::{App, Body};

pub mod data;
pub mod pages;
pub mod site;
pub mod texts;
pub mod web;

use site::Site;

async fn nosniff(request: nyx::axum::http::Request<Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// All routes of the site, for the given data.
pub fn router(site: Arc<Site>) -> Router {
    Router::new()
        .route("/", get(pages::home))
        .route("/thema/{event_id}", get(pages::topic))
        .route("/start", get(pages::start))
        .route("/land", get(pages::states))
        .route("/land/{code}", get(pages::state))
        .route("/staedte", get(pages::cities))
        .route("/staedte/{city_id}", get(pages::city))
        .route("/verzeichnis", get(pages::directory))
        .route("/entry/{entry_id}", get(pages::entry))
        .route("/about", get(pages::about))
        .route("/api/services", get(pages::api_services))
        .route("/api/services/{entry_id}", get(pages::api_service))
        .route("/api/lifeevents", get(pages::api_lifeevents))
        .route("/api/cities", get(pages::api_cities))
        .route("/api/meta", get(pages::api_meta))
        .route("/assets/app.css", get(pages::stylesheet))
        .route("/assets/speculation.json", get(pages::speculation))
        .route("/robots.txt", get(pages::robots))
        .fallback(pages::not_found)
        .layer(middleware::from_fn(nosniff))
        .with_state(site)
}

/// The finished app: the site, gzip, and the `/health` and `/metrics` endpoints of Nyx.
pub fn app() -> App {
    let site = Arc::new(Site::new(data::Data::embedded()));
    App::from_router(router(site))
        .with_compression()
        .with_metrics()
}
