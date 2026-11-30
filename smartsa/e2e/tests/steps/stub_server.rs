//! A real HTTP server for the E2E stubs: it serves an axum app on a free local
//! port, on its own thread and tokio runtime, and stops when dropped.

use std::net::TcpListener as StdListener;
use std::thread::JoinHandle;

use axum::Router;
use tokio::sync::oneshot;

/// A running stub server; it stops when dropped.
#[derive(Debug)]
pub struct StubServer {
    port: u16,
    shutdown: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl StubServer {
    /// Serves `app` on `127.0.0.1` at a free port.
    pub fn start(app: Router) -> Self {
        let listener = StdListener::bind("127.0.0.1:0").expect("bind a free local port");
        listener
            .set_nonblocking(true)
            .expect("a non-blocking listener");
        let port = listener.local_addr().expect("the stub's address").port();
        let (shutdown, stopped) = oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("the stub's runtime");
            runtime.block_on(async move {
                let listener =
                    tokio::net::TcpListener::from_std(listener).expect("the stub's listener");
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
            shutdown: Some(shutdown),
            thread: Some(thread),
        }
    }

    /// The local port the stub listens on.
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for StubServer {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
