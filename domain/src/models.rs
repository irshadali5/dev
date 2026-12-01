use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AdminUserSummary {
    pub id: Uuid,
    pub email: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Article {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub body: String, // This will store the HTML or MD content
    pub published: bool,
    pub author_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    
    // We can populate tags manually if needed
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub content_html: String,
    pub github_url: Option<String>,
    pub live_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub architecture: Option<String>,
    #[serde(default)]
    pub benchmarks: Option<String>,
    #[serde(default)]
    pub lessons_learned: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub author_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookMeta {
    pub slug: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub description: String,
    pub author: String,
    pub published: bool,
    pub tags: Vec<String>,
    pub created_at: String,
    pub chapters: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineItem {
    pub id: Uuid,
    pub item_type: String,
    pub title: String,
    pub organization: String,
    pub period: String,
    pub description: String,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: Uuid,
    pub category: String,
    pub name: String,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactMessage {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub message: String,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsletterSubscriber {
    pub id: Uuid,
    pub email: String,
    pub is_active: bool,
    pub subscribed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaygroundResponse {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct GithubActivityItem {
    pub repo: String,
    pub event_type: String,
    pub message: String,
    pub created_at: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct BookmarkItem {
    pub slug: String,
    pub title: String,
    pub doc_type: String,
    pub url: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SiteProfile {
    pub title: String,
    pub short_name: String,
    pub tagline: String,
    pub author: String,
    pub handle: String,
    pub role: String,
    pub email: String,
    pub bio: String,
    pub site_url: String,
    pub github_url: String,
    pub linkedin_url: String,
    pub twitter_url: Option<String>,
    pub twitter_handle: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct UsesItem {
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct UsesCategory {
    pub icon: String,
    pub title: String,
    pub items: Vec<UsesItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct UsesConfig {
    pub badge: String,
    pub heading: String,
    pub intro: String,
    pub categories: Vec<UsesCategory>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ArchitecturePillar {
    pub icon: String,
    pub title: String,
    pub description: String,
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct TerminalSkillLevel {
    pub name: String,
    pub bar: String,
    pub percent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct HomeConfig {
    pub hero_status: String,
    pub hero_pills: Vec<String>,
    pub pillars_label: String,
    pub pillars_title: String,
    pub pillars_subtitle: String,
    pub pillars: Vec<ArchitecturePillar>,
    pub terminal_stack: String,
    pub terminal_status: String,
    pub terminal_skills: Vec<TerminalSkillLevel>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArticleComment {
    pub id: String,
    pub article_slug: String,
    pub author_name: String,
    pub author_email: String,
    pub body: String,
    pub approved: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SystemOverview {
    pub total_views: u64,
    pub unread_messages: usize,
    pub pending_comments: usize,
    pub subscribers: usize,
    pub articles_count: usize,
    pub projects_count: usize,
    pub books_count: usize,
    pub skills_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditLogEntry {
    pub id: String,
    pub action: String,
    pub target: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemePalette {
    pub bg_primary: String,
    pub bg_secondary: String,
    pub bg_tertiary: String,
    pub bg_card: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_tertiary: String,
    pub accent: String,
    pub accent_hover: String,
    pub accent_light: String,
    pub accent_glow: String,
    pub border: String,
    #[serde(default = "default_success_color")]
    pub success: String,
    #[serde(default = "default_warning_color")]
    pub warning: String,
    #[serde(default = "default_danger_color")]
    pub danger: String,
    #[serde(default = "default_info_color")]
    pub info: String,
}

fn default_success_color() -> String { "#10b981".to_string() }
fn default_warning_color() -> String { "#f59e0b".to_string() }
fn default_danger_color() -> String { "#ef4444".to_string() }
fn default_info_color() -> String { "#38bdf8".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemeTypography {
    pub font_sans: String,
    pub font_mono: String,
    pub nav_height: String,
    pub radius_sm: String,
    pub radius_md: String,
    pub radius_lg: String,
    pub radius_xl: String,
}

impl Default for ThemeTypography {
    fn default() -> Self {
        Self {
            font_sans: "'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif".to_string(),
            font_mono: "'JetBrains Mono', 'Fira Code', monospace".to_string(),
            nav_height: "80px".to_string(),
            radius_sm: "6px".to_string(),
            radius_md: "12px".to_string(),
            radius_lg: "16px".to_string(),
            radius_xl: "24px".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemePreset {
    pub id: String,
    pub label: String,
    pub description: String,
    pub light: ThemePalette,
    pub dark: ThemePalette,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ThemeConfig {
    pub default_mode: String,
    pub active_preset: String,
    #[serde(default)]
    pub typography: ThemeTypography,
    pub presets: Vec<ThemePreset>,
}

fn sanitize_css_value(raw: &str) -> String {
    raw.chars()
        .filter(|c| !matches!(c, '{' | '}' | ';' | '<' | '>' | '\n' | '\r'))
        .collect::<String>()
        .trim()
        .to_string()
}

fn sanitize_css_ident(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

fn write_palette_vars(out: &mut String, p: &ThemePalette) {
    out.push_str(&format!("  --bg-primary: {};\n", sanitize_css_value(&p.bg_primary)));
    out.push_str(&format!("  --bg-secondary: {};\n", sanitize_css_value(&p.bg_secondary)));
    out.push_str(&format!("  --bg-tertiary: {};\n", sanitize_css_value(&p.bg_tertiary)));
    out.push_str(&format!("  --bg-card: {};\n", sanitize_css_value(&p.bg_card)));
    out.push_str(&format!("  --text-primary: {};\n", sanitize_css_value(&p.text_primary)));
    out.push_str(&format!("  --text-secondary: {};\n", sanitize_css_value(&p.text_secondary)));
    out.push_str(&format!("  --text-tertiary: {};\n", sanitize_css_value(&p.text_tertiary)));
    out.push_str(&format!("  --accent: {};\n", sanitize_css_value(&p.accent)));
    out.push_str(&format!("  --accent-hover: {};\n", sanitize_css_value(&p.accent_hover)));
    out.push_str(&format!("  --accent-light: {};\n", sanitize_css_value(&p.accent_light)));
    out.push_str(&format!("  --accent-glow: {};\n", sanitize_css_value(&p.accent_glow)));
    out.push_str(&format!("  --border: {};\n", sanitize_css_value(&p.border)));
    out.push_str(&format!("  --color-success: {};\n", sanitize_css_value(&p.success)));
    out.push_str(&format!("  --color-warning: {};\n", sanitize_css_value(&p.warning)));
    out.push_str(&format!("  --color-danger: {};\n", sanitize_css_value(&p.danger)));
    out.push_str(&format!("  --color-info: {};\n", sanitize_css_value(&p.info)));
}

impl ThemeConfig {
    pub fn active_preset_ref(&self) -> Option<&ThemePreset> {
        self.presets
            .iter()
            .find(|p| p.id == self.active_preset)
            .or_else(|| self.presets.first())
    }

    /// Generates safe CSS custom property rules for SSR `<Style>` and `/api/theme.css`.
    pub fn to_css(&self) -> String {
        let mut out = String::with_capacity(4096);
        let t = &self.typography;

        if let Some(active) = self.active_preset_ref() {
            out.push_str(":root {\n");
            write_palette_vars(&mut out, &active.light);
            out.push_str(&format!("  --font-sans: {};\n", sanitize_css_value(&t.font_sans)));
            out.push_str(&format!("  --font-mono: {};\n", sanitize_css_value(&t.font_mono)));
            out.push_str(&format!("  --nav-height: {};\n", sanitize_css_value(&t.nav_height)));
            out.push_str(&format!("  --radius-sm: {};\n", sanitize_css_value(&t.radius_sm)));
            out.push_str(&format!("  --radius-md: {};\n", sanitize_css_value(&t.radius_md)));
            out.push_str(&format!("  --radius-lg: {};\n", sanitize_css_value(&t.radius_lg)));
            out.push_str(&format!("  --radius-xl: {};\n", sanitize_css_value(&t.radius_xl)));
            out.push_str("}\n");

            out.push_str("[data-theme=\"dark\"] {\n");
            write_palette_vars(&mut out, &active.dark);
            out.push_str("}\n");
        }

        for preset in &self.presets {
            let id = sanitize_css_ident(&preset.id);
            if id.is_empty() {
                continue;
            }
            out.push_str(&format!("[data-preset=\"{}\"] {{\n", id));
            write_palette_vars(&mut out, &preset.light);
            out.push_str("}\n");

            out.push_str(&format!("[data-theme=\"dark\"][data-preset=\"{}\"] {{\n", id));
            write_palette_vars(&mut out, &preset.dark);
            out.push_str("}\n");
        }

        out
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            default_mode: "dark".to_string(),
            active_preset: "violet".to_string(),
            typography: ThemeTypography::default(),
            presets: vec![
                ThemePreset {
                    id: "violet".to_string(),
                    label: "Indigo Violet".to_string(),
                    description: "Crisp airy light mode and deep obsidian indigo dark mode.".to_string(),
                    light: ThemePalette {
                        bg_primary: "#fafafa".to_string(),
                        bg_secondary: "#ffffff".to_string(),
                        bg_tertiary: "#f3f4f6".to_string(),
                        bg_card: "#ffffff".to_string(),
                        text_primary: "#0f172a".to_string(),
                        text_secondary: "#475569".to_string(),
                        text_tertiary: "#64748b".to_string(),
                        accent: "#4f46e5".to_string(),
                        accent_hover: "#4338ca".to_string(),
                        accent_light: "#eef2ff".to_string(),
                        accent_glow: "rgba(79, 70, 229, 0.15)".to_string(),
                        border: "#e2e8f0".to_string(),
                        success: "#059669".to_string(),
                        warning: "#d97706".to_string(),
                        danger: "#dc2626".to_string(),
                        info: "#0284c7".to_string(),
                    },
                    dark: ThemePalette {
                        bg_primary: "#090a0f".to_string(),
                        bg_secondary: "#11131e".to_string(),
                        bg_tertiary: "#181b2a".to_string(),
                        bg_card: "#11131e".to_string(),
                        text_primary: "#f8fafc".to_string(),
                        text_secondary: "#94a3b8".to_string(),
                        text_tertiary: "#64748b".to_string(),
                        accent: "#6366f1".to_string(),
                        accent_hover: "#818cf8".to_string(),
                        accent_light: "rgba(99, 102, 241, 0.15)".to_string(),
                        accent_glow: "rgba(99, 102, 241, 0.3)".to_string(),
                        border: "#1e293b".to_string(),
                        success: "#34d399".to_string(),
                        warning: "#fbbf24".to_string(),
                        danger: "#f87171".to_string(),
                        info: "#38bdf8".to_string(),
                    },
                },
                ThemePreset {
                    id: "emerald".to_string(),
                    label: "Emerald Terminal".to_string(),
                    description: "Clean mint-slate light mode and deep forest terminal dark mode.".to_string(),
                    light: ThemePalette {
                        bg_primary: "#f8faf9".to_string(),
                        bg_secondary: "#ffffff".to_string(),
                        bg_tertiary: "#ecfdf5".to_string(),
                        bg_card: "#ffffff".to_string(),
                        text_primary: "#06281e".to_string(),
                        text_secondary: "#335c4e".to_string(),
                        text_tertiary: "#5c7d70".to_string(),
                        accent: "#059669".to_string(),
                        accent_hover: "#047857".to_string(),
                        accent_light: "#d1fae5".to_string(),
                        accent_glow: "rgba(5, 150, 105, 0.18)".to_string(),
                        border: "#d1e7dd".to_string(),
                        success: "#059669".to_string(),
                        warning: "#d97706".to_string(),
                        danger: "#dc2626".to_string(),
                        info: "#0284c7".to_string(),
                    },
                    dark: ThemePalette {
                        bg_primary: "#070d0b".to_string(),
                        bg_secondary: "#0d1714".to_string(),
                        bg_tertiary: "#13221d".to_string(),
                        bg_card: "#0d1714".to_string(),
                        text_primary: "#ecfdf5".to_string(),
                        text_secondary: "#94b8aa".to_string(),
                        text_tertiary: "#638578".to_string(),
                        accent: "#10b981".to_string(),
                        accent_hover: "#34d399".to_string(),
                        accent_light: "rgba(16, 185, 129, 0.16)".to_string(),
                        accent_glow: "rgba(16, 185, 129, 0.3)".to_string(),
                        border: "#1d352d".to_string(),
                        success: "#34d399".to_string(),
                        warning: "#fbbf24".to_string(),
                        danger: "#f87171".to_string(),
                        info: "#38bdf8".to_string(),
                    },
                },
                ThemePreset {
                    id: "ocean".to_string(),
                    label: "Nordic Ocean".to_string(),
                    description: "Arctic sky light mode and deep cyan-slate dark mode.".to_string(),
                    light: ThemePalette {
                        bg_primary: "#f7fafc".to_string(),
                        bg_secondary: "#ffffff".to_string(),
                        bg_tertiary: "#edf2f7".to_string(),
                        bg_card: "#ffffff".to_string(),
                        text_primary: "#0c1e2e".to_string(),
                        text_secondary: "#3b556e".to_string(),
                        text_tertiary: "#647e96".to_string(),
                        accent: "#0284c7".to_string(),
                        accent_hover: "#0369a1".to_string(),
                        accent_light: "#e0f2fe".to_string(),
                        accent_glow: "rgba(2, 132, 199, 0.18)".to_string(),
                        border: "#cbd5e1".to_string(),
                        success: "#059669".to_string(),
                        warning: "#d97706".to_string(),
                        danger: "#dc2626".to_string(),
                        info: "#0284c7".to_string(),
                    },
                    dark: ThemePalette {
                        bg_primary: "#080e16".to_string(),
                        bg_secondary: "#0f1826".to_string(),
                        bg_tertiary: "#162336".to_string(),
                        bg_card: "#0f1826".to_string(),
                        text_primary: "#f0f9ff".to_string(),
                        text_secondary: "#94aec7".to_string(),
                        text_tertiary: "#637e99".to_string(),
                        accent: "#0ea5e9".to_string(),
                        accent_hover: "#38bdf8".to_string(),
                        accent_light: "rgba(14, 165, 233, 0.16)".to_string(),
                        accent_glow: "rgba(14, 165, 233, 0.3)".to_string(),
                        border: "#1e324a".to_string(),
                        success: "#34d399".to_string(),
                        warning: "#fbbf24".to_string(),
                        danger: "#f87171".to_string(),
                        info: "#38bdf8".to_string(),
                    },
                },
                ThemePreset {
                    id: "amber".to_string(),
                    label: "Solar Amber".to_string(),
                    description: "Warm parchment editorial light mode and volcanic amber dark mode.".to_string(),
                    light: ThemePalette {
                        bg_primary: "#fdfbf7".to_string(),
                        bg_secondary: "#ffffff".to_string(),
                        bg_tertiary: "#f6efe2".to_string(),
                        bg_card: "#ffffff".to_string(),
                        text_primary: "#1c150c".to_string(),
                        text_secondary: "#5c4a35".to_string(),
                        text_tertiary: "#857158".to_string(),
                        accent: "#d97706".to_string(),
                        accent_hover: "#b45309".to_string(),
                        accent_light: "#fef3c7".to_string(),
                        accent_glow: "rgba(217, 119, 6, 0.18)".to_string(),
                        border: "#e8dcc8".to_string(),
                        success: "#059669".to_string(),
                        warning: "#d97706".to_string(),
                        danger: "#dc2626".to_string(),
                        info: "#0284c7".to_string(),
                    },
                    dark: ThemePalette {
                        bg_primary: "#0f0c08".to_string(),
                        bg_secondary: "#1a140d".to_string(),
                        bg_tertiary: "#261e14".to_string(),
                        bg_card: "#1a140d".to_string(),
                        text_primary: "#fef9ef".to_string(),
                        text_secondary: "#bfb09b".to_string(),
                        text_tertiary: "#8a7b66".to_string(),
                        accent: "#f59e0b".to_string(),
                        accent_hover: "#fbbf24".to_string(),
                        accent_light: "rgba(245, 158, 11, 0.16)".to_string(),
                        accent_glow: "rgba(245, 158, 11, 0.3)".to_string(),
                        border: "#33281b".to_string(),
                        success: "#34d399".to_string(),
                        warning: "#fbbf24".to_string(),
                        danger: "#f87171".to_string(),
                        info: "#38bdf8".to_string(),
                    },
                },
                ThemePreset {
                    id: "rose".to_string(),
                    label: "Rose Pine".to_string(),
                    description: "Soft blossom dawn light mode and twilight rose dark mode.".to_string(),
                    light: ThemePalette {
                        bg_primary: "#faf4ed".to_string(),
                        bg_secondary: "#fffaf3".to_string(),
                        bg_tertiary: "#f2e9e1".to_string(),
                        bg_card: "#fffaf3".to_string(),
                        text_primary: "#2a2438".to_string(),
                        text_secondary: "#6e6a86".to_string(),
                        text_tertiary: "#908caa".to_string(),
                        accent: "#e11d48".to_string(),
                        accent_hover: "#be123c".to_string(),
                        accent_light: "#ffe4e6".to_string(),
                        accent_glow: "rgba(225, 29, 72, 0.18)".to_string(),
                        border: "#dfdad9".to_string(),
                        success: "#059669".to_string(),
                        warning: "#d97706".to_string(),
                        danger: "#e11d48".to_string(),
                        info: "#0284c7".to_string(),
                    },
                    dark: ThemePalette {
                        bg_primary: "#120f1a".to_string(),
                        bg_secondary: "#1a1626".to_string(),
                        bg_tertiary: "#241e33".to_string(),
                        bg_card: "#1a1626".to_string(),
                        text_primary: "#f4effa".to_string(),
                        text_secondary: "#b4abc4".to_string(),
                        text_tertiary: "#7e7591".to_string(),
                        accent: "#f43f5e".to_string(),
                        accent_hover: "#fb7185".to_string(),
                        accent_light: "rgba(244, 63, 94, 0.16)".to_string(),
                        accent_glow: "rgba(244, 63, 94, 0.3)".to_string(),
                        border: "#302842".to_string(),
                        success: "#34d399".to_string(),
                        warning: "#fbbf24".to_string(),
                        danger: "#fb7185".to_string(),
                        info: "#38bdf8".to_string(),
                    },
                },
                ThemePreset {
                    id: "catppuccin".to_string(),
                    label: "Catppuccin Mocha".to_string(),
                    description: "Pastel Latte light mode and velvety Mocha mauve dark mode.".to_string(),
                    light: ThemePalette {
                        bg_primary: "#eff1f5".to_string(),
                        bg_secondary: "#ffffff".to_string(),
                        bg_tertiary: "#e6e9ef".to_string(),
                        bg_card: "#ffffff".to_string(),
                        text_primary: "#4c4f69".to_string(),
                        text_secondary: "#6c6f85".to_string(),
                        text_tertiary: "#8c8fa1".to_string(),
                        accent: "#8839ef".to_string(),
                        accent_hover: "#722ed1".to_string(),
                        accent_light: "#f3e8ff".to_string(),
                        accent_glow: "rgba(136, 57, 239, 0.18)".to_string(),
                        border: "#ccd0da".to_string(),
                        success: "#40a02b".to_string(),
                        warning: "#df8e1d".to_string(),
                        danger: "#d20f39".to_string(),
                        info: "#1e66f5".to_string(),
                    },
                    dark: ThemePalette {
                        bg_primary: "#11111b".to_string(),
                        bg_secondary: "#1e1e2e".to_string(),
                        bg_tertiary: "#313244".to_string(),
                        bg_card: "#181825".to_string(),
                        text_primary: "#cdd6f4".to_string(),
                        text_secondary: "#a6adc8".to_string(),
                        text_tertiary: "#7f849c".to_string(),
                        accent: "#cba6f7".to_string(),
                        accent_hover: "#b4befe".to_string(),
                        accent_light: "rgba(203, 166, 247, 0.16)".to_string(),
                        accent_glow: "rgba(203, 166, 247, 0.3)".to_string(),
                        border: "#313244".to_string(),
                        success: "#a6e3a1".to_string(),
                        warning: "#f9e2af".to_string(),
                        danger: "#f38ba8".to_string(),
                        info: "#89b4fa".to_string(),
                    },
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasskeyRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub credential_id: String,
    pub passkey_json: String,
    pub label: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasskeySummary {
    pub id: Uuid,
    pub label: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasskeyChallengeResponse {
    pub challenge_id: String,
    pub options_json: String,
}
