pub mod models;

#[cfg(test)]
mod tests {
    use super::models::*;
    use uuid::Uuid;

    #[test]
    fn test_models_json_serialization() {
        let subscriber = NewsletterSubscriber {
            id: Uuid::new_v4(),
            email: "engineer@example.com".to_string(),
            is_active: true,
            subscribed_at: chrono::Utc::now(),
        };

        let json = serde_json::to_string(&subscriber).expect("Serialization failed");
        let deserialized: NewsletterSubscriber = serde_json::from_str(&json).expect("Deserialization failed");
        assert_eq!(subscriber.email, deserialized.email);
        assert_eq!(subscriber.is_active, deserialized.is_active);

        let playground = PlaygroundResponse {
            success: true,
            stdout: "42\n".to_string(),
            stderr: String::new(),
        };
        let p_json = serde_json::to_string(&playground).expect("Playground serialize failed");
        assert!(p_json.contains("42"));
    }

    #[test]
    fn test_models_ron_serialization() {
        let overview = SystemOverview {
            total_views: 420,
            unread_messages: 2,
            pending_comments: 1,
            subscribers: 50,
            articles_count: 10,
            projects_count: 6,
            books_count: 4,
            skills_count: 25,
        };
        let ron_str = ron::ser::to_string_pretty(&overview, ron::ser::PrettyConfig::default())
            .expect("RON serialization failed");
        let parsed: SystemOverview = ron::from_str(&ron_str).expect("RON deserialization failed");
        assert_eq!(overview, parsed);
    }
}
