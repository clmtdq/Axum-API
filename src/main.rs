use axum::{Json, Router, extract::Path, http::StatusCode, response::IntoResponse, routing::get};
use serde_json::{Value, json};
//use tokio::*;

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Erreur lors de l'écoute du signal CTRL+C");

    println!("Arrêt du serveur... À la prochaine ! 👋");
}

#[derive(Debug)]
enum ApiError {
    NotFound,
    InvalidInput(String),
    InternalError,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "Data not found".to_string()),
            ApiError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error".to_string(),
            ),
        };

        let body = Json(json!({"error": error_message}));

        (status, body).into_response()
    }
}

async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "message": "Server is running",
    }))
}

async fn main_handler() -> String {
    "Hello World".to_string()
}

async fn get_user(Path(id): Path<u32>) -> Result<String, ApiError> {
    if id == 0 {
        return Err(ApiError::InvalidInput("ID can't be 0".to_string()));
    }
    //Ok(format!("Voici l'utilisateur numéro {}", id))
    let content = tokio::fs::read_to_string("src/users.json")
        .await
        .map_err(|_| ApiError::InternalError)?;

    let json: Value = serde_json::from_str(&content).map_err(|_| ApiError::InternalError)?;

    let user = json
        .as_array()
        .and_then(|list| list.iter().find(|usr| usr["id"] == id))
        .ok_or(ApiError::NotFound)?;

    Ok(format! {"id: {} | name : {}", user["id"], user["name"]})
}

async fn get_users() -> Result<Json<Value>, ApiError> {
    Err(ApiError::InternalError)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(main_handler))
        .route("/users/", get(get_users))
        .route("/users/{id}", get(get_user))
        .route("/health_check", get(health_check));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind TCP Listener !");

    println!("Serveur On !");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}
