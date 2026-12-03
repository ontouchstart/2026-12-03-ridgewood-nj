use axum::routing::{get, post};
use axum::response::sse::{Sse, Event};
use axum::Json;
use std::net::SocketAddr;
use tokio::signal;
use ridgewood_marketing_api::Municipality;

// Add these for robust CORS
use tower_http::cors::{Any, CorsLayer}; 

mod mcp_tools;

use futures_util::stream::Stream;
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_credentials(false)
        .max_age(std::time::Duration::from_secs(3600));

    let app = axum::Router::new()
        // Standard API routes
        .route("/towns/ridgewood", get(get_ridgewood))
        // MCP Routes
        .route("/mcp/tools", get(list_mcp_tools))
        .route("/mcp/sse", get(mcp_sse_handler))
        // The new universal message endpoint for MCP
        .route("/mcp/message", post(handle_mcp_message)) 
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Server running with full MCP support on http://localhost:3000");
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

// --- MCP Handlers ---

async fn list_mcp_tools() -> Json<Vec<mcp_tools::Tool>> {
    Json(mcp_tools::list_tools())
}

/// The "Mailbox": Handles the handshake AND the tool calls
async fn handle_mcp_message(Json(payload): Json<serde_json::Value>) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {
    let method = payload["method"].as_str().ok_or((axum::http::StatusCode::BAD_REQUEST, "Missing method".to_string()))?;

    match method {
        "initialize" => {
            // This is the handshake the client is looking for
            let response = serde_json::json!({
                "jsonrpc": "2.0",
                "id": payload["id"],
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "ridgewood-marketing-api",
                        "version": "1.0.0"
                    }
                }
            });
            Ok(Json(response))
        }
        "tools/call" => {
            // This is how the client calls the tools we defined
            let name = payload["params"]["name"].as_str().ok_or((axum::http::StatusCode::BAD_REQUEST, "Missing tool name".to_string()))?;
            let args = payload["params"]["arguments"].clone();
            
            match mcp_tools::handle_tool_call(name, args).await {
                Ok(result) => Ok(Json(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": payload["id"],
                    "result": result
                }))),
                Err(e) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e)),
            }
        }
        _ => Err((axum::http::StatusCode::BAD_REQUEST, format!("Method {} not supported", method))),
    }
}

/// SSE Handler: Keeps the connection open for the AI Agent
async fn mcp_sse_handler() -> Sse<impl Stream<Item = Result<Event, std::convert::Infallible>>> {
    let (tx, rx) = tokio::sync::mpsc::channel(1);

    // FIX: Wrap the message in a JSON object instead of raw text
    let _ = tx.send(Event::default().data(serde_json::json!({"status": "connected"}).to_string())).await;

    // Spawn a background task to send a "ping" every 20 seconds
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(20));
        loop {
            interval.tick().await;
            // FIX: Wrap the ping in a JSON object
            if tx.send(Event::default().data(serde_json::json!({"status": "ping"}).to_string())).await.is_err() {
                break; 
            }
        }
    });

    Sse::new(tokio_stream::wrappers::ReceiverStream::new(rx).map(Ok))
}

// --- Standard Handlers ---

async fn get_ridgewood() -> Json<Municipality> {
    let data = Municipality::get_ridgewood_data();
    Json(data)
}

// --- Graceful Shutdown Logic ---

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to listen for event");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => println!("\nShutdown signal received (Ctrl+C)"),
        _ = terminate => println!("\nShutdown signal received (SIGTERM)"),
    }
}
