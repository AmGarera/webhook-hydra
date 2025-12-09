use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json},
    Form,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::{AppState, WebhookTarget};

/// Receives incoming webhook and forwards to all enabled targets
/// Returns immediately with 200 OK without waiting for forwards to complete
pub async fn webhook_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    println!("Received webhook, body length: {} bytes", body.len());

    let targets = state.targets.read().await;
    let enabled_targets: Vec<WebhookTarget> = targets
        .iter()
        .filter(|t| t.enabled)
        .cloned()
        .collect();

    println!("Forwarding to {} enabled target(s)", enabled_targets.len());

    // Spawn async tasks to forward webhooks concurrently
    let mut handles = Vec::new();
    for target in enabled_targets {
        let client = state.client.clone();
        let body = body.clone();
        let headers = headers.clone();

        let handle = tokio::spawn(async move {
            // Build request with relevant headers
            let mut req = client.post(&target.url);

            // Copy relevant headers (Content-Type, User-Agent, etc.)
            if let Some(content_type) = headers.get("content-type") {
                req = req.header("content-type", content_type);
            }
            if let Some(user_agent) = headers.get("user-agent") {
                req = req.header("user-agent", user_agent);
            }

            // Send the webhook
            match req.body(body).send().await {
                Ok(response) => {
                    println!(
                        "✓ Forwarded to {} ({}): {}",
                        target.name,
                        target.url,
                        response.status()
                    );
                }
                Err(e) => {
                    eprintln!("✗ Failed to forward to {} ({}): {}", target.name, target.url, e);
                }
            }
        });

        handles.push(handle);
    }

    // Wait for all forwards to complete
    for handle in handles {
        let _ = handle.await;
    }

    (StatusCode::OK, "Webhook received and forwarded")
}

/// Health check endpoint
pub async fn health_handler() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

/// Returns all webhook targets as JSON
pub async fn get_targets(State(state): State<AppState>) -> impl IntoResponse {
    let targets = state.targets.read().await;
    Json(targets.clone())
}

/// Form data for adding a new target
#[derive(Deserialize)]
pub struct AddTargetForm {
    pub name: String,
    pub url: String,
}

/// Adds a new webhook target
pub async fn add_target(
    State(state): State<AppState>,
    Form(form): Form<AddTargetForm>,
) -> impl IntoResponse {
    let target = WebhookTarget {
        id: Uuid::new_v4(),
        name: form.name.clone(),
        url: form.url.clone(),
        enabled: true,
    };

    let mut targets = state.targets.write().await;
    targets.push(target.clone());
    println!("Added target: {} -> {}", form.name, form.url);

    Json(target)
}

/// Form data for updating a target
#[derive(Deserialize)]
pub struct UpdateTargetForm {
    pub id: String,
    pub name: String,
    pub url: String,
    pub enabled: String,
}

/// Updates an existing webhook target
pub async fn update_target(
    State(state): State<AppState>,
    Form(form): Form<UpdateTargetForm>,
) -> impl IntoResponse {
    let target_id = match Uuid::parse_str(&form.id) {
        Ok(id) => id,
        Err(_) => return (StatusCode::BAD_REQUEST, "Invalid UUID").into_response(),
    };

    let enabled = form.enabled == "true";

    let mut targets = state.targets.write().await;
    if let Some(target) = targets.iter_mut().find(|t| t.id == target_id) {
        target.name = form.name;
        target.url = form.url;
        target.enabled = enabled;
        println!("Updated target: {} (enabled: {})", target.name, enabled);
        (StatusCode::OK, "Target updated").into_response()
    } else {
        (StatusCode::NOT_FOUND, "Target not found").into_response()
    }
}

/// Form data for deleting a target
#[derive(Deserialize)]
pub struct DeleteTargetForm {
    pub id: String,
}

/// Deletes a webhook target
pub async fn delete_target(
    State(state): State<AppState>,
    Form(form): Form<DeleteTargetForm>,
) -> impl IntoResponse {
    let target_id = match Uuid::parse_str(&form.id) {
        Ok(id) => id,
        Err(_) => return (StatusCode::BAD_REQUEST, "Invalid UUID").into_response(),
    };

    let mut targets = state.targets.write().await;
    let initial_len = targets.len();
    targets.retain(|t| t.id != target_id);

    if targets.len() < initial_len {
        println!("Deleted target with ID: {}", target_id);
        (StatusCode::OK, "Target deleted").into_response()
    } else {
        (StatusCode::NOT_FOUND, "Target not found").into_response()
    }
}
