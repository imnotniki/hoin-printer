use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

use crate::escpos_printer::UsbPrinter;

#[derive(Clone)]
pub struct PrinterConfig {
    pub vid: u16,
    pub pid: u16,
    pub interface: u8,
    pub out_ep: u8,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
enum Align {
    Left,
    Center,
    Right,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
enum Font {
    A,
    B,
    C,
}

#[derive(Deserialize, Debug)]
pub struct PrintRequest {
    text: String,
    #[serde(default = "default_align")]
    align: Align,
    #[serde(default = "default_font")]
    font: Font,
    #[serde(default = "default_width")]
    width: u8,
    #[serde(default = "default_height")]
    height: u8,
    #[serde(default)]
    bold: bool,
    #[serde(default)]
    underline: u8,
    #[serde(default = "default_feed")]
    feed: u8,
    #[serde(default)]
    cut: bool,
}

fn default_align() -> Align { Align::Left }
fn default_font() -> Font { Font::A }
fn default_width() -> u8 { 1 }
fn default_height() -> u8 { 1 }
fn default_feed() -> u8 { 3 }

#[derive(Serialize)]
struct PrintResponse {
    success: bool,
    message: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    success: bool,
    error: String,
}

async fn print_handler(
    State(config): State<Arc<PrinterConfig>>,
    Json(req): Json<PrintRequest>,
) -> impl IntoResponse {
    match execute_print(&config, req) {
        Ok(_) => (
            StatusCode::OK,
            Json(PrintResponse {
                success: true,
                message: "Print job sent successfully".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(PrintResponse {
                success: false,
                message: format!("Print failed: {}", e),
            }),
        ),
    }
}

fn execute_print(config: &PrinterConfig, req: PrintRequest) -> rusb::Result<()> {
    let mut printer = UsbPrinter::new(config.vid, config.pid, config.interface, config.out_ep)?;
    printer.init()?;

    match req.align {
        Align::Left => printer.set_align(0)?,
        Align::Center => printer.set_align(1)?,
        Align::Right => printer.set_align(2)?,
    };

    match req.font {
        Font::A => printer.set_font(0)?,
        Font::B => printer.set_font(1)?,
        Font::C => printer.set_font(2)?,
    };

    printer.set_size(req.width, req.height)?;
    printer.set_bold(req.bold)?;
    printer.set_underline(req.underline)?;
    printer.textln(&req.text)?;

    if req.feed > 0 {
        printer.feed(req.feed)?;
    }

    if req.cut {
        printer.cut()?;
    }

    Ok(())
}

pub async fn run_server(addr: SocketAddr, config: PrinterConfig) -> Result<(), Box<dyn std::error::Error>> {
    let state = Arc::new(config);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/print", post(print_handler))
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Server listening on http://{}", addr);
    
    axum::serve(listener, app).await?;

    Ok(())
}