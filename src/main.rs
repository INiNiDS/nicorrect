pub mod engine;
pub mod models;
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
use std::env;
use std::sync::Arc;
use axum::routing::any;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::error;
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
    #[arg(
        short,
        long,
        default_value_t = false,
        conflicts_with = "start_a_server"
    )]
    /// Open Tui (opens automatically if text doesn't supply)
    ot: bool,
    #[arg(short, long, default_value_t = false)]
    /// Starts a server
    start_a_server: bool,
}

struct AppState {
    engine: Engine,
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv()?;
    let args = Args::parse();
    let engine = Engine::new();

    let (non_blocking_writer, _guard) =
        tracing_appender::non_blocking(tracing_appender::rolling::daily("logs", "app.log"));
    let terminal_layer = tracing_subscriber::fmt::layer();
    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(non_blocking_writer)
        .with_ansi(false);

    tracing_subscriber::registry()
        .with(EnvFilter::new("info,tower_http=debug"))
        .with(terminal_layer)
        .with(file_layer)
        .init();

    match args.text {
        Some(texts) => {
            for text in &texts {
                println!("{}", engine.fix(text)?)
            }
            if args.ot {
                let mut app = App::new(Some(texts.join("\n")), Fixed::NotFixed, engine);
                app.run()?;
            }
        }
        None => {
            let mut app = App::new(None, Fixed::Empty, engine);
            app.run()?;
        }
    }
    let state = AppState { engine };
    if args.start_a_server {
        start_a_server(state).await?;
    }
    Ok(())
}

async fn start_a_server(state: AppState) -> color_eyre::Result<()> {
    let router = Router::new()
        .route("/fix", axum::routing::post(axfix))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::new().allow_origin(Any))
        .with_state(Arc::from(state)); // Be Careful!!
    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        env::var("API_LISTENER")?,
        env::var("API_LISTENER_PORT")?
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
            .wrap_err("Problem with fixing text")?,
    };
    Ok(Json(fixed))
}
