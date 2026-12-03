use serde::{Deserialize, Serialize};
use ridgewood_marketing_api::Municipality;

#[derive(Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// Returns the "Menu" of tools available to the AI Agent
pub fn list_tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "get_municipality_info".to_string(),
            description: "Get general statistics, coordinates, and chamber of commerce info for a town.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "town_name": { "type": "string", "description": "The name of the town (e.g., Ridgewood)" }
                },
                "required": ["town_name"]
            }),
        },
        Tool {
            name: "get_influencers".to_string(),
            description: "Get a list of local influencers for a specific town.".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "town_name": { "type": "string", "description": "The name of the town" }
                },
                "required": ["town_name"]
            }),
        },
    ]
}

/// Executes the logic for the tools
pub async fn handle_tool_call(name: &str, args: serde_json::Value) -> Result<serde_json::Value, String> {
    match name {
        "get_municipality_info" | "get_influencers" => {
            let town_name = args["town_name"].as_str().ok_or("Missing town_name")?;
            
            // In a real app, you'd query a database. 
            // Here, we use our "Source of Truth" factory.
            let data = Municipality::get_ridgewood_data(); 
            
            // Return the data as JSON for the AI to consume
            Ok(serde_json::to_value(data).map_err(|e| e.to_string())?)
        }
        _ => Err(format!("Tool {} not found", name)),
    }
}
