mod audio;
mod caches;
mod documents;
mod error;
mod gzip;
mod library;
mod storage;

use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use documents::Failure;
use library::Service;
use nas_app_core::prepare_socket;
use serde_json::json;
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{net::UnixListener, sync::watch};

/// Identity of the application, also written in its exports.
const ID: &str = "nas-music-library";

/// Name of the library created at the first start.
const FIRST_LIBRARY: &str = "Musica";

/// Time left to the open requests at the end. A track being played would hold the process for as
/// long as it lasts.
const GRACE: Duration = Duration::from_secs(3);

/// What the page may load and run. A script slipped into it is not run, and nothing is loaded from
/// another site.
const CONTENT_POLICY: &str = "default-src 'self'; \
    style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: blob:; \
    object-src 'none'; \
    base-uri 'none'; \
    form-action 'none'; \
    frame-ancestors 'self'";

async fn health() -> impl IntoResponse {
    Json(json!({"status":"ok","version":env!("CARGO_PKG_VERSION")}))
}

/// Uses `NAS_UI_DIR` when set, then the packaged `dist` beside the binary, then the repository
/// build.
fn ui_dir_for(
    configured: Option<PathBuf>,
    executable: Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    if let Some(path) = configured {
        return Ok(path);
    }
    let executable = executable?;
    let binary_dir = executable.parent().ok_or("Invalid executable path")?;
    let packaged = binary_dir
        .parent()
        .ok_or("Invalid executable path")?
        .join("dist");
    if packaged.join("index.html").is_file() {
        Ok(packaged)
    } else {
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist/axum"))
    }
}

async fn static_file(State(ui_dir): State<Arc<Path>>, uri: Uri, headers: HeaderMap) -> Response {
    let mut response = nas_app_core::serve_static(&ui_dir, uri.path(), &headers).await;
    response.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_POLICY),
    );
    response
}

/// Reads the socket path from `--listen`, falling back to the one set by the launcher.
fn socket_path(args: Vec<OsString>, configured: Option<OsString>) -> Result<PathBuf, String> {
    let mut listen = configured;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--listen" {
            listen = Some(args.next().ok_or("--listen requires a socket path")?);
        } else {
            return Err(format!("Unrecognized argument: {}", arg.to_string_lossy()));
        }
    }
    let path = PathBuf::from(listen.ok_or("Provide --listen or NAS_APP_SOCKET")?);
    if path.as_os_str().is_empty() {
        return Err("Empty socket path".into());
    }
    Ok(path)
}

/// Opens the database beside the cover cache, with a first library when there is none.
async fn open_service(database: &Path) -> Result<Service, Failure> {
    let covers = database.with_file_name("covers");
    let pool = documents::open(database).await?;
    let service = Service::new(pool, covers, storage::Storage::from_env);
    let libraries = library::store::libraries(&service.database)
        .await
        .map_err(|error| error.code())?;
    if libraries.is_empty() {
        library::store::create(&service.database, FIRST_LIBRARY)
            .await
            .map_err(|error| error.code())?;
    }
    Ok(service)
}

fn router(service: &Arc<Service>, ui_dir: &Path) -> Router {
    Router::new()
        .route("/health", get(health))
        .fallback(get(static_file))
        .with_state(Arc::from(ui_dir))
        .merge(library::routes::router(Arc::clone(service)))
        .merge(caches::router(Arc::clone(service)))
        .merge(documents::router(
            service.database.clone(),
            &["preferences"],
        ))
}

async fn run(
    args: Vec<OsString>,
    configured_socket: Option<OsString>,
    configured_ui: Option<PathBuf>,
    database: PathBuf,
    shutdown_signal: impl std::future::Future<Output = ()> + Send + 'static,
) -> Result<(), Failure> {
    let path = socket_path(args, configured_socket)?;
    let ui_dir = ui_dir_for(
        configured_ui,
        env::current_exe().map_err(|error| error.to_string()),
    )?;
    if !ui_dir.join("index.html").is_file() {
        return Err(format!("Frontend not found: {}", ui_dir.display()).into());
    }
    let service = Arc::new(open_service(&database).await?);

    prepare_socket(&path).await?;
    let listener = UnixListener::bind(&path)?;
    let app = router(&service, &ui_dir);
    println!("nas-music-library listening on {}", path.display());
    let watcher = tokio::spawn(library::watcher::run(Arc::clone(&service)));

    let (ending, mut ended) = watch::channel(false);
    let server = axum::serve(nas_app_core::LauncherOnly::new(listener), app)
        .with_graceful_shutdown(async move {
            shutdown_signal.await;
            let _ = ending.send(true);
        });
    let result = tokio::select! {
        result = async { server.await } => result,
        () = async {
            let _ = ended.wait_for(|ending| *ending).await;
            tokio::time::sleep(GRACE).await;
        } => Ok(()),
    };
    service.stop();
    watcher.abort();
    if let Err(error) = tokio::fs::remove_file(&path).await {
        eprintln!("unable to remove the socket ({error})");
    }
    result?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Failure> {
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    run(
        env::args_os().skip(1).collect(),
        env::var_os("NAS_APP_SOCKET"),
        env::var_os("NAS_UI_DIR").map(PathBuf::from),
        documents::database_path(
            env::var_os("NAS_DB_PATH"),
            env::var_os("STATE_DIRECTORY"),
            "music-library.sqlite3",
        )?,
        async move {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {},
                _ = terminate.recv() => {},
            }
        },
    )
    .await
}

#[cfg(test)]
#[path = "../tests/main.rs"]
mod tests;

#[cfg(test)]
#[path = "../tests/support.rs"]
mod test_support;
