//! A stub of the GitHub release downloads for the install scenarios: a real
//! HTTP server on a free local port, on its own thread and tokio runtime. It
//! serves `latest/download/<asset>` and `download/<tag>/<asset>` from files the
//! scenario adds, so no test touches the network.

use std::collections::BTreeMap;
use std::net::TcpListener as StdListener;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;

use axum::Router;
use axum::extract::{Path, State};
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use tokio::sync::oneshot;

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
    port: u16,
    releases: Shared,
    shutdown: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl StubReleases {
    /// Starts the stub on `127.0.0.1` at a free port, with no release.
    pub fn start() -> Self {
        let listener = StdListener::bind("127.0.0.1:0").expect("bind a free local port");
        listener
            .set_nonblocking(true)
            .expect("a non-blocking listener");
        let port = listener.local_addr().expect("the stub's address").port();
        let releases: Shared = Arc::new(Mutex::new(Releases::default()));
        let (shutdown, stopped) = oneshot::channel::<()>();
        let state = Arc::clone(&releases);
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("the stub's runtime");
            runtime.block_on(async move {
                let listener =
                    tokio::net::TcpListener::from_std(listener).expect("the stub's listener");
                let app = Router::new()
                    .route("/latest/download/{asset}", get(latest))
                    .route("/download/{tag}/{asset}", get(tagged))
                    .with_state(state);
                axum::serve(listener, app)
                    .with_graceful_shutdown(async move {
                        let _ = stopped.await;
                    })
                    .await
                    .expect("the stub serves");
            });
        });
        Self {
            port,
            releases,
            shutdown: Some(shutdown),
            thread: Some(thread),
        }
    }

    /// The base URL `SMARTSA_RELEASES_URL` names: `http://127.0.0.1:<port>`.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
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
    #[allow(dead_code, reason = "checked by scenarios of later task groups")]
    pub fn requests(&self) -> Vec<String> {
        self.releases().log.clone()
    }
}

impl Drop for StubReleases {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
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
