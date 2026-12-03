use axum::Json;
use crate::mcp_tools;

pub async fn handle_mcp_message(
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {
    let method = payload["method"].as_str().ok_or((axum::http::StatusCode::BAD_REQUEST, "Missing method".to_string()))?;

    match method {
        "initialize" => {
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
