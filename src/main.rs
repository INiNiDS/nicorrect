pub mod engine;
pub mod models;
pub mod nn;
pub mod tui;

use crate::engine::Engine;
use crate::models::{FixedText, IncomingText};
use crate::tui::App;
use crate::tui::Fixed;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use clap::Parser;
use color_eyre::eyre::WrapErr;
use reqwest::Url;
use std::env;
use std::sync::Arc;
use tokio::task::JoinHandle;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::{error, info};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub struct AppError(pub color_eyre::eyre::Report);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        error!(error = ?self.0, "Internal Server Error");

        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Something went wrong at the server. Please try again.",
        )
            .into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<color_eyre::eyre::Report>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Write text to analyze
    text: Option<Vec<String>>,
    #[arg(short, long, default_value_t = false)]
    /// Open Tui (opens automatically if text doesn't supply)
    ot: bool,
    #[arg(short, long, default_value_t = false)]
    /// Starts a server
    start_a_server: bool,
    /// Sends all requests to another remote
    #[arg(
        short,
        long,
        conflicts_with = "start_a_server",
        value_name = "URL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "https://nicorrect.ininids.hackclub.app/"
    )]
    remote: Option<Url>,
}

struct AppState {
    engine: Arc<Engine>,
}

// Now it's medium complexity with 95%, but... let be like this.
#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();
    let args = Args::parse();
    let engine = Arc::new(Engine::new(args.remote.clone()));

    let (is_tui_mode, _guard) = register_logging(&args);

    if let Some(texts) = &args.text {
        for text in texts {
            println!("{}", engine.fix(text).await?)
        }

        if !args.ot && !args.start_a_server {
            return Ok(());
        }
    }

    let server_handle = start_server_if_should(args.start_a_server, Arc::clone(&engine));

    if is_tui_mode {
        let initial_text = args.text.map(|t| t.join("\n"));
        let status = if initial_text.is_some() {
            Fixed::NotFixed
        } else {
            Fixed::Empty
        };

        let mut app = App::new(initial_text, status, Arc::clone(&engine));
        let tui_res = app.run();

        if let Some(handle) = server_handle {
            handle.abort();
        }

        tui_res?;
    } else if let Some(handle) = server_handle {
        info!("Server running. Press Ctrl with C to abort \"_\"");
        tokio::signal::ctrl_c().await?;
        handle.abort()
    }

    Ok(())
}

async fn start_a_server(state: AppState) -> color_eyre::Result<()> {
    let router = Router::new()
        .route("/fix", axum::routing::post(axfix))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(Arc::from(state)); // Be Careful!!
    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        env::var("API_LISTENER").unwrap_or("0.0.0.0".to_string()), // Be Careful too!!
        env::var("API_LISTENER_PORT").unwrap_or("9123".to_string())
    ))
    .await?;
    axum::serve(listener, router).await?;
    Ok(())
}

#[tracing::instrument(skip(state, payload))]
async fn axfix(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<IncomingText>,
) -> Result<Json<FixedText>, AppError> {
    let fixed = FixedText {
        text: state
            .engine
            .fix(&payload.text)
            .await
            .wrap_err("Problem with fixing text")?,
    };
    Ok(Json(fixed))
}

// Returns is tui mode
fn register_logging(args: &Args) -> (bool, WorkerGuard) {
    let (non_blocking_writer, guard) =
        tracing_appender::non_blocking(tracing_appender::rolling::daily("logs", "app.log"));
    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(non_blocking_writer)
        .with_ansi(false); // Kinda took from quizni

    let is_tui_mode = args.ot || (args.text.is_none() && !args.start_a_server);
    let terminal_layer = if !is_tui_mode {
        Some(tracing_subscriber::fmt::layer())
    } else {
        None
    };

    tracing_subscriber::registry()
        .with(EnvFilter::new("info,tower_http=debug"))
        .with(file_layer)
        .with(terminal_layer)
        .with(tracing_error::ErrorLayer::default())
        .init();
    (is_tui_mode, guard)
}

fn start_server_if_should(should: bool, engine: Arc<Engine>) -> Option<JoinHandle<()>> {
    if should {
        let state = AppState {
            engine: Arc::clone(&engine),
        };
        Some(tokio::spawn(async move {
            if let Err(err) = start_a_server(state).await {
                error!("Can't run server: {err}");
            }
        }))
    } else {
        None
    }
}
