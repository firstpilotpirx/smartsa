//! A stub of the GitHub release downloads for the install scenarios: a real
//! HTTP server on a free local port, on its own thread and tokio runtime. It
//! serves `latest/download/<asset>` and `download/<tag>/<asset>` from files the
//! scenario adds, so no test touches the network.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use axum::Router;
use axum::extract::{Path, State};
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use super::stub_server::StubServer;

/// The releases the stub serves and the paths it was asked for.
#[derive(Debug, Default)]
struct Releases {
    /// tag -> (asset name -> bytes).
    assets: BTreeMap<String, BTreeMap<String, Vec<u8>>>,
    latest: Option<String>,
    log: Vec<String>,
}

type Shared = Arc<Mutex<Releases>>;

/// A running stub release server; it stops when dropped.
#[derive(Debug)]
pub struct StubReleases {
    server: StubServer,
    releases: Shared,
}

impl StubReleases {
    /// Starts the stub on `127.0.0.1` at a free port, with no release.
    pub fn start() -> Self {
        let releases: Shared = Arc::new(Mutex::new(Releases::default()));
        let app = Router::new()
            .route("/latest/download/{asset}", get(latest))
            .route("/download/{tag}/{asset}", get(tagged))
            .with_state(Arc::clone(&releases));
        Self {
            server: StubServer::start(app),
            releases,
        }
    }

    /// The base URL `SMARTSA_RELEASES_URL` names: `http://127.0.0.1:<port>`.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.server.port())
    }

    fn releases(&self) -> MutexGuard<'_, Releases> {
        self.releases.lock().expect("the stub's releases")
    }

    /// Serves `bytes` as the asset `name` of the release `tag`.
    pub fn add_asset(&self, tag: &str, name: &str, bytes: Vec<u8>) {
        self.releases()
            .assets
            .entry(tag.to_owned())
            .or_default()
            .insert(name.to_owned(), bytes);
    }

    /// Makes `tag` the latest release.
    pub fn set_latest(&self, tag: &str) {
        self.releases().latest = Some(tag.to_owned());
    }

    /// Every request path received so far, in order.
    pub fn requests(&self) -> Vec<String> {
        self.releases().log.clone()
    }
}

fn serve(state: &Shared, uri: &Uri, tag: Option<&str>, asset: &str) -> Response {
    let mut releases = state.lock().expect("the stub's releases");
    releases.log.push(uri.path().to_owned());
    let tag = tag.map(str::to_owned).or_else(|| releases.latest.clone());
    let bytes = tag
        .and_then(|tag| releases.assets.get(&tag))
        .and_then(|assets| assets.get(asset))
        .cloned();
    match bytes {
        Some(bytes) => bytes.into_response(),
        None => (StatusCode::NOT_FOUND, "Not Found").into_response(),
    }
}

async fn latest(State(state): State<Shared>, uri: Uri, Path(asset): Path<String>) -> Response {
    serve(&state, &uri, None, &asset)
}

async fn tagged(
    State(state): State<Shared>,
    uri: Uri,
    Path((tag, asset)): Path<(String, String)>,
) -> Response {
    serve(&state, &uri, Some(&tag), &asset)
}
