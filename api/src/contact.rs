use leptos::*;
#[cfg(feature = "ssr")]
use crate::auth::{enforce_rate_limit, verify_admin};

#[server(SubmitContactForm, "/api")]
pub async fn submit_contact_form(
    name: String,
    email: String,
    message: String,
    honeypot: Option<String>,
) -> Result<bool, ServerFnError> {
    if honeypot.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false) {
        return Ok(true);
    }
    if name.is_empty() || email.is_empty() || message.is_empty() {
        return Err(ServerFnError::new("All fields are required".to_string()));
    }
    
    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("contact", 5, 300) {
            return Err(ServerFnError::new("Too many contact requests. Please try again later.".to_string()));
        }
        use database::repositories::ContactRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = ContactRepository::new(conn);
        repo.save_message(&name, &email, &message).await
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
    let webhook_url = std::env::var("CONTACT_WEBHOOK_URL").ok().filter(|s| !s.trim().is_empty());
    let resend_key = std::env::var("RESEND_API_KEY").ok().filter(|s| !s.trim().is_empty());
    if webhook_url.is_none() && resend_key.is_none() {
        return;
    }

    let cfg = config::SiteConfig::load();
    let notify_to = std::env::var("NOTIFY_EMAIL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| cfg.email.clone());

    leptos::spawn_local(async move {
        let client = reqwest::Client::new();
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
            let host = cfg.site_url.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');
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
        return Err(ServerFnError::new("Valid email address is required".to_string()));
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
pub async fn subscribe_newsletter(email: String, honeypot: Option<String>) -> Result<bool, ServerFnError> {
    if honeypot.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false) {
        return Ok(true);
    }
    if email.is_empty() || !email.contains('@') {
        return Err(ServerFnError::new("Valid email address is required".to_string()));
    }
    
    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("newsletter", 5, 300) {
            return Err(ServerFnError::new("Too many subscription requests. Please try again later.".to_string()));
        }
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn);
        repo.subscribe(&email).await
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
        let msgs = repo.get_messages().await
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
        let subs = repo.get_subscribers().await.map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(subs.len())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(SendNewsletterCampaign, "/api")]
pub async fn send_newsletter_campaign(subject: String, body_markdown: String) -> Result<usize, ServerFnError> {
    if subject.trim().is_empty() || body_markdown.trim().is_empty() {
        return Err(ServerFnError::new("Subject and body are required.".to_string()));
    }

    #[cfg(feature = "ssr")]
    {
        verify_admin().await?;
        use database::repositories::NewsletterRepository;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = NewsletterRepository::new(conn);
        let subs = repo.get_subscribers().await.map_err(|e| ServerFnError::new(e.to_string()))?;
        if subs.is_empty() {
            return Ok(0);
        }

        let resend_key = std::env::var("RESEND_API_KEY").ok().filter(|s| !s.trim().is_empty());
        let webhook_url = std::env::var("CONTACT_WEBHOOK_URL").ok().filter(|s| !s.trim().is_empty());
        if resend_key.is_none() && webhook_url.is_none() {
            return Err(ServerFnError::new("Configure RESEND_API_KEY or CONTACT_WEBHOOK_URL in .env to send broadcasts.".to_string()));
        }

        let cfg = config::SiteConfig::load();
        let base_url = cfg.site_url.trim_end_matches('/').to_string();
        let host = base_url.trim_start_matches("https://").trim_start_matches("http://");
        let from = std::env::var("MAIL_FROM").unwrap_or_else(|_| format!("{} <noreply@{}>", cfg.author, host));
        let html_body = markdown::MarkdownService::parse_to_html(&body_markdown);
        let client = reqwest::Client::new();
        let mut sent = 0usize;

        if let Some(api_key) = resend_key {
            for sub in &subs {
                let unsub_url = format!("{}/unsubscribe?email={}", base_url, sub.email);
                let full_html = format!(
                    "{}<hr/><p style=\"font-size:12px;color:#64748b;\">You received this because you subscribed at {}. <a href=\"{}\">Unsubscribe</a></p>",
                    html_body, base_url, unsub_url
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
                    "content": format!("Newsletter broadcast \"{}\" queued for {} subscribers:\n{}", subject, subs.len(), body_markdown),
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

