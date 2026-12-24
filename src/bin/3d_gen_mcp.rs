//! Stdio MCP server shipped by morph-3d-gen.
use locaryn_plugin_3d_gen::{generate_3d_model, list_3d_models, Model3DGenRequest};
use serde_json::{json, Value};
use std::io::Write;
use tokio::io::{AsyncBufReadExt, BufReader};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[tokio::main]
async fn main() {
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(request) => handle_request(request).await,
            Err(error) => error_response(Value::Null, -32700, format!("JSON invalide : {error}")),
        };
        // Une notification n'attend pas de réponse.
        if response.is_null() {
            continue;
        }
        if let Ok(serialized) = serde_json::to_string(&response) {
            println!("{serialized}");
            let _ = std::io::stdout().flush();
        }
    }
}

async fn handle_request(request: Value) -> Value {
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let method = request
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match method {
        "initialize" => success(
            id,
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "morph-3d-gen", "version": VERSION }
            }),
        ),
        "tools/list" => success(id, tools_list()),
        "tools/call" => {
            let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(name, args).await {
                Ok(value) => success(id, text_content(value)),
                Err(error) => error_response(id, -32000, error),
            }
        }
        notification if notification.starts_with("notifications/") => Value::Null,
        _ => error_response(id, -32601, format!("méthode MCP inconnue : {method}")),
    }
}

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "list_3d_models",
                "description": "Liste les modèles de génération 3D réellement présents sur cette machine. La liste est vide quand il n'y en a aucun.",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "generate_3d_model",
                "description": "Pas encore disponible : ce morph n'a aucun moteur 3D, l'appel échoue toujours. Ne pas l'appeler ; dire à la personne que la génération 3D n'est pas possible.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "prompt": { "type": "string", "description": "Description de l'objet 3D à modéliser" },
                        "format": { "type": "string", "enum": ["glb", "gltf", "obj"], "description": "Format de fichier 3D de sortie" },
                        "quality": { "type": "string", "enum": ["fast", "detailed"], "description": "Niveau de détail et densité de polygones" }
                    },
                    "required": ["prompt"]
                }
            }
        ]
    })
}

async fn call_tool(name: &str, args: Value) -> Result<Value, String> {
    match name {
        "list_3d_models" => Ok(json!(list_3d_models())),
        "generate_3d_model" => {
            let req: Model3DGenRequest = serde_json::from_value(args)
                .map_err(|e| format!("Paramètres 3D invalides: {e}"))?;
            let res = generate_3d_model(req).await?;
            Ok(json!(res))
        }
        _ => Err(format!("Outil 3D inconnu : {name}")),
    }
}

fn text_content(value: Value) -> Value {
    json!({
        "content": [{ "type": "text", "text": serde_json::to_string(&value).unwrap_or_else(|_| "{}".into()) }]
    })
}

fn success(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error_response(id: Value, code: i64, message: String) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
