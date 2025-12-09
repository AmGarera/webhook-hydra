use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Represents a webhook target that can receive forwarded webhooks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookTarget {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub enabled: bool,
}

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    /// Thread-safe list of webhook targets
    pub targets: Arc<RwLock<Vec<WebhookTarget>>>,
    /// HTTP client for forwarding webhooks
    pub client: reqwest::Client,
}

impl AppState {
    /// Creates a new AppState instance
    pub fn new() -> Self {
        Self {
            targets: Arc::new(RwLock::new(Vec::new())),
            client: reqwest::Client::new(),
        }
    }

    /// Loads webhook targets from WEBHOOK_TARGETS environment variable
    /// Expected format: JSON array of objects with name and url fields
    /// Example: [{"name":"Home1","url":"http://ha1.local/webhook"},{"name":"Home2","url":"http://ha2.local/webhook"}]
    pub async fn load_from_env(&self) {
        if let Ok(targets_json) = std::env::var("WEBHOOK_TARGETS") {
            match serde_json::from_str::<Vec<serde_json::Value>>(&targets_json) {
                Ok(target_configs) => {
                    let mut targets = self.targets.write().await;
                    for config in target_configs {
                        if let (Some(name), Some(url)) = (
                            config.get("name").and_then(|v| v.as_str()),
                            config.get("url").and_then(|v| v.as_str()),
                        ) {
                            targets.push(WebhookTarget {
                                id: Uuid::new_v4(),
                                name: name.to_string(),
                                url: url.to_string(),
                                enabled: true,
                            });
                            println!("Loaded target from env: {} -> {}", name, url);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Failed to parse WEBHOOK_TARGETS: {}", e);
                }
            }
        }
    }
}
