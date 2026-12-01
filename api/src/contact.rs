use leptos::*;
#[cfg(feature = "ssr")]
use crate::auth::{enforce_rate_limit, verify_admin};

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

#[cfg(feature = "ssr")]
fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[cfg(feature = "ssr")]
fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[server(SubmitContactForm, "/api")]
pub async fn submit_contact_form(
    name: String,
    email: String,
    message: String,
    honeypot: Option<String>,
) -> Result<bool, ServerFnError> {
    if honeypot
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
    {
        return Ok(true);
    }
    let name = name.trim().to_string();
    let email = email.trim().to_string();
    let message = message.trim().to_string();
    if name.is_empty() || email.is_empty() || message.is_empty() {
        return Err(ServerFnError::new("All fields are required".to_string()));
    }
    if name.len() > 120 || email.len() > 254 || message.len() > 5000 {
        return Err(ServerFnError::new(
            "Input exceeds maximum allowed length".to_string(),
        ));
    }

    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("contact", 5, 300) {
            return Err(ServerFnError::new(
                "Too many contact requests. Please try again later.".to_string(),
            ));
        }
        use database::repositories::ContactRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ContactRepository::new(conn);
        repo.save_message(&name, &email, &message)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        spawn_contact_notification(name, email, message);
        Ok(true)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[cfg(feature = "ssr")]
fn spawn_contact_notification(name: String, email: String, message: String) {
    let webhook_url = std::env::var("CONTACT_WEBHOOK_URL")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let resend_key = std::env::var("RESEND_API_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty());
    if webhook_url.is_none() && resend_key.is_none() {
        return;
    }

    let cfg = config::SiteConfig::load();
    let notify_to = std::env::var("NOTIFY_EMAIL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| cfg.email.clone());

    tokio::spawn(async move {
        let client = http_client();
        if let Some(url) = webhook_url {
            let _ = client
                .post(&url)
                .json(&serde_json::json!({
                    "content": format!("New contact from {} <{}>:\n{}", name, email, message),
                    "name": name,
                    "email": email,
                    "message": message,
                }))
                .send()
                .await;
        }
        if let Some(api_key) = resend_key {
            let host = cfg
                .site_url
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .trim_end_matches('/');
            let from = std::env::var("MAIL_FROM")
                .unwrap_or_else(|_| format!("Portfolio <noreply@{}>", host));
            let _ = client
                .post("https://api.resend.com/emails")
                .bearer_auth(api_key)
                .json(&serde_json::json!({
                    "from": from,
                    "to": [notify_to],
                    "subject": format!("New contact message from {}", name),
                    "text": format!("From: {} <{}>\n\n{}", name, email, message),
                }))
                .send()
                .await;
        }
    });
}

#[server(UnsubscribeNewsletter, "/api")]
pub async fn unsubscribe_newsletter(email: String) -> Result<bool, ServerFnError> {
    if email.is_empty() || !email.contains('@') {
        return Err(ServerFnError::new(
            "Valid email address is required".to_string(),
        ));
    }

    #[cfg(feature = "ssr")]
    {
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn);
        repo.unsubscribe(&email)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(true)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(SubscribeNewsletter, "/api")]
pub async fn subscribe_newsletter(
    email: String,
    honeypot: Option<String>,
) -> Result<bool, ServerFnError> {
    if honeypot
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
    {
        return Ok(true);
    }
    if email.is_empty() || !email.contains('@') {
        return Err(ServerFnError::new(
            "Valid email address is required".to_string(),
        ));
    }

    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("newsletter", 5, 300) {
            return Err(ServerFnError::new(
                "Too many subscription requests. Please try again later.".to_string(),
            ));
        }
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn);
        repo.subscribe(&email)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(true)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetContactMessages, "/api")]
pub async fn get_contact_messages() -> Result<Vec<domain::models::ContactMessage>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ContactRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ContactRepository::new(conn);
        let msgs = repo
            .get_messages()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(msgs)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(GetNewsletterSubscriberCount, "/api")]
pub async fn get_newsletter_subscriber_count() -> Result<usize, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn);
        let subs = repo
            .get_subscribers()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(subs.len())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(SendNewsletterCampaign, "/api")]
pub async fn send_newsletter_campaign(
    subject: String,
    body_markdown: String,
) -> Result<usize, ServerFnError> {
    if subject.trim().is_empty() || body_markdown.trim().is_empty() {
        return Err(ServerFnError::new(
            "Subject and body are required.".to_string(),
        ));
    }

    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn);
        let subs = repo
            .get_subscribers()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        if subs.is_empty() {
            return Ok(0);
        }

        let resend_key = std::env::var("RESEND_API_KEY")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let webhook_url = std::env::var("CONTACT_WEBHOOK_URL")
            .ok()
            .filter(|s| !s.trim().is_empty());
        if resend_key.is_none() && webhook_url.is_none() {
            return Err(ServerFnError::new(
                "Configure RESEND_API_KEY or CONTACT_WEBHOOK_URL in .env to send broadcasts."
                    .to_string(),
            ));
        }

        let cfg = config::SiteConfig::load();
        let base_url = cfg.site_url.trim_end_matches('/').to_string();
        let host = base_url
            .trim_start_matches("https://")
            .trim_start_matches("http://");
        let from = std::env::var("MAIL_FROM")
            .unwrap_or_else(|_| format!("{} <noreply@{}>", cfg.author, host));
        let html_body = markdown::MarkdownService::parse_to_html(&body_markdown);
        let client = http_client();
        let mut sent = 0usize;

        if let Some(api_key) = resend_key {
            let escaped_base = escape_html(&base_url);
            for sub in &subs {
                let unsub_url = format!("{}/unsubscribe?email={}", base_url, percent_encode(&sub.email));
                let escaped_unsub = escape_html(&unsub_url);
                let full_html = format!(
                    "{}<hr/><p style=\"font-size:12px;color:#64748b;\">You received this because you subscribed at {}. <a href=\"{}\">Unsubscribe</a></p>",
                    html_body, escaped_base, escaped_unsub
                );
                if let Ok(resp) = client
                    .post("https://api.resend.com/emails")
                    .bearer_auth(&api_key)
                    .json(&serde_json::json!({
                        "from": from,
                        "to": [sub.email],
                        "subject": subject,
                        "html": full_html,
                    }))
                    .send()
                    .await
                {
                    if resp.status().is_success() {
                        sent += 1;
                    }
                }
            }
        } else if let Some(url) = webhook_url {
            let _ = client
                .post(&url)
                .json(&serde_json::json!({
                    "content": format!(
                        "Newsletter broadcast \"{}\" queued for {} subscribers:\n{}",
                        subject,
                        subs.len(),
                        body_markdown
                    ),
                    "subject": subject,
                    "subscriber_count": subs.len(),
                }))
                .send()
                .await;
            sent = subs.len();
        }

        Ok(sent)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (subject, body_markdown);
        unreachable!()
    }
}

#[server(MarkContactMessageRead, "/api")]
pub async fn mark_contact_message_read(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ContactRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ContactRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.mark_as_read(uuid)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("mark_message_read", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}

#[server(DeleteContactMessage, "/api")]
pub async fn delete_contact_message(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::ContactRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ContactRepository::new(conn.clone());
        let uuid = uuid::Uuid::parse_str(&id).map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.delete_message(uuid)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("delete_message", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}

#[server(GetNewsletterSubscribers, "/api")]
pub async fn get_newsletter_subscribers(
) -> Result<Vec<domain::models::NewsletterSubscriber>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn);
        repo.get_subscribers()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(RemoveNewsletterSubscriber, "/api")]
pub async fn remove_newsletter_subscriber(email: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn.clone());
        repo.unsubscribe(&email)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("remove_subscriber", &email, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = email;
        unreachable!()
    }
}

#[server(GetAllNewsletterSubscribers, "/api")]
pub async fn get_all_newsletter_subscribers(
) -> Result<Vec<domain::models::NewsletterSubscriber>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        crate::auth::verify_admin().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::NewsletterRepository::new(conn);
        repo.get_all_subscribers()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(AdminCreateSubscriber, "/api")]
pub async fn admin_create_subscriber(
    email: String,
) -> Result<domain::models::NewsletterSubscriber, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        crate::auth::verify_admin().await?;
        let clean = email.trim().to_lowercase();
        if clean.is_empty() || !clean.contains('@') {
            return Err(ServerFnError::new("Please enter a valid email address."));
        }
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::NewsletterRepository::new(conn.clone());
        let sub = repo
            .subscribe(&clean)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("create_subscriber", &clean, "success").await;
        Ok(sub)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = email;
        unreachable!()
    }
}

#[server(AdminUpdateSubscriber, "/api")]
pub async fn admin_update_subscriber(
    id: String,
    email: String,
    is_active: bool,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        crate::auth::verify_admin().await?;
        let uid = uuid::Uuid::parse_str(id.trim())
            .map_err(|_| ServerFnError::new("Invalid subscriber ID."))?;
        let clean = email.trim().to_lowercase();
        if clean.is_empty() || !clean.contains('@') {
            return Err(ServerFnError::new("Please enter a valid email address."));
        }
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::NewsletterRepository::new(conn.clone());
        repo.update_subscriber(uid, &clean, is_active)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("update_subscriber", &clean, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (id, email, is_active);
        unreachable!()
    }
}

#[server(AdminDeleteSubscriber, "/api")]
pub async fn admin_delete_subscriber(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        crate::auth::verify_admin().await?;
        let uid = uuid::Uuid::parse_str(id.trim())
            .map_err(|_| ServerFnError::new("Invalid subscriber ID."))?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::NewsletterRepository::new(conn.clone());
        repo.delete_subscriber_by_id(uid)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("delete_subscriber", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}
