use parcelhub::app;
use parcelhub::config::Config;
use std::path::PathBuf;

pub struct TestServer {
    pub base: String,
    pub client: reqwest::Client,
}

pub async fn start() -> TestServer {
    let reports_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reports");
    let config = Config {
        port: 0,
        reports_dir,
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move { axum::serve(listener, app::router(app::state(&config))).await });
    TestServer {
        base: format!("http://{addr}"),
        client: reqwest::Client::new(),
    }
}

impl TestServer {
    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }
}
