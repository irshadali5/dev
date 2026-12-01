use leptos::*;
#[cfg(feature = "ssr")]
use crate::auth::enforce_rate_limit;

#[cfg(feature = "ssr")]
fn http_client() -> &'static reqwest::Client {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .unwrap_or_default()
    })
}

#[server(RunRustCode, "/api")]
pub async fn run_rust_code(
    code: String,
) -> Result<domain::models::PlaygroundResponse, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("playground", 15, 60) {
            return Err(ServerFnError::new(
                "Rate limit exceeded. Please wait before running more code.".to_string(),
            ));
        }
        if code.len() > 32 * 1024 {
            return Err(ServerFnError::new(
                "Code snippet exceeds maximum 32 KB limit.".to_string(),
            ));
        }
        if !shared::CircuitBreaker::allow("rust_playground", 60) {
            return Err(ServerFnError::new(
                "Rust Playground is temporarily unavailable. Please try again in a minute."
                    .to_string(),
            ));
        }

        use serde_json::json;

        let client = http_client();
        let payload = json!({
            "channel": "stable",
            "mode": "debug",
            "edition": "2021",
            "crateType": "bin",
            "tests": false,
            "code": code,
            "backtrace": false
        });

        let resp = match client
            .post("https://play.rust-lang.org/execute")
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                shared::CircuitBreaker::record_success("rust_playground");
                resp
            }
            Ok(resp) => {
                shared::CircuitBreaker::record_failure("rust_playground", 3);
                return Err(ServerFnError::new(format!(
                    "Rust Playground returned HTTP {}",
                    resp.status()
                )));
            }
            Err(e) => {
                shared::CircuitBreaker::record_failure("rust_playground", 3);
                return Err(ServerFnError::new(format!(
                    "Failed to connect to Rust Playground: {}",
                    e
                )));
            }
        };

        let res_json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ServerFnError::new(format!("Failed to parse response: {}", e)))?;

        let success = res_json
            .get("success")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let stdout = res_json
            .get("stdout")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let stderr = res_json
            .get("stderr")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        Ok(domain::models::PlaygroundResponse {
            success,
            stdout,
            stderr,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = code;
        unreachable!()
    }
}

#[server(GetGithubActivity, "/api")]
pub async fn get_github_activity() -> Result<Vec<domain::models::GithubActivityItem>, ServerFnError>
{
    #[cfg(feature = "ssr")]
    {
        use shared::{CircuitBreaker, MemoryCache};
        let cache_key = "github_activity_events".to_string();
        if let Some(items) =
            MemoryCache::get_postcard::<Vec<domain::models::GithubActivityItem>>(&cache_key)
        {
            return Ok(items);
        }

        let cfg = config::SiteConfig::load();
        let gh_user = cfg
            .github_url
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("username");

        let mut results = Vec::new();
        if CircuitBreaker::allow("github_api", 120) {
            let client = http_client();
            let api_url = format!("https://api.github.com/users/{}/events/public", gh_user);
            match client
                .get(&api_url)
                .header("User-Agent", "dev-portfolio-app")
                .send()
                .await
            {
                Ok(res) if res.status().is_success() => {
                    CircuitBreaker::record_success("github_api");
                    if let Ok(events) = res.json::<serde_json::Value>().await {
                        if let Some(arr) = events.as_array() {
                            for ev in arr.iter().take(6) {
                                let event_type = ev
                                    .get("type")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("PushEvent")
                                    .to_string();
                                let repo = ev
                                    .get("repo")
                                    .and_then(|r| r.get("name"))
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("dev")
                                    .to_string();
                                let created_at = ev
                                    .get("created_at")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();

                                let message = ev
                                    .get("payload")
                                    .and_then(|p| p.get("commits"))
                                    .and_then(|c| c.as_array())
                                    .and_then(|a| a.first())
                                    .and_then(|commit| commit.get("message"))
                                    .and_then(|m| m.as_str())
                                    .unwrap_or("Repository update")
                                    .to_string();

                                let url = format!("https://github.com/{}", repo);

                                results.push(domain::models::GithubActivityItem {
                                    repo,
                                    event_type,
                                    message,
                                    created_at,
                                    url,
                                });
                            }
                        }
                    }
                }
                _ => {
                    CircuitBreaker::record_failure("github_api", 3);
                }
            }
        }

        if results.is_empty() {
            results.push(domain::models::GithubActivityItem {
                repo: format!("{}/dev", gh_user),
                event_type: "PushEvent".to_string(),
                message: "feat: high performance distributed systems architecture & full text search".to_string(),
                created_at: "Recent".to_string(),
                url: cfg.github_url,
            });
        }

        MemoryCache::insert_postcard(cache_key, &results);

        Ok(results)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}
