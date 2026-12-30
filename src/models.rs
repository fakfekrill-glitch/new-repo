use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortfolioData {
    #[serde(default)]
    pub is_placeholder: bool,
    pub profile: Profile,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub capabilities: Vec<Capability>,
    #[serde(default)]
    pub notes: Vec<TechnicalNote>,
    #[serde(default)]
    pub experience: Vec<Experience>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub monogram: String,
    pub role: String,
    pub location: String,
    pub availability: String,
    pub hero_headline: String,
    pub hero_summary: String,
    #[serde(default)]
    pub bio_paragraphs: Vec<String>,
    pub email_placeholder: String,
    #[serde(default)]
    pub email_is_configured: bool,
    pub github_url: Option<String>,
    pub linkedin_url: Option<String>,
    pub website_label: String,
    #[serde(default)]
    pub cv_url: Option<String>,
    #[serde(default)]
    pub cv_label: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub avatar_alt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub index: String,
    pub title: String,
    pub category: String,
    pub year: String,
    pub role: String,
    pub summary: String,
    pub problem: String,
    pub approach: String,
    pub outcome: String,
    #[serde(default)]
    pub stack: Vec<String>,
    pub status_label: String,
    #[serde(default)]
    pub featured: bool,
    pub repo_url: Option<String>,
    #[serde(default)]
    pub releases_url: Option<String>,
    pub demo_url: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub image_alt: Option<String>,
    #[serde(default)]
    pub video_url: Option<String>,
    #[serde(default)]
    pub poster_url: Option<String>,
    #[serde(default)]
    pub video_alt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub index: String,
    pub area: String,
    pub description: String,
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechnicalNote {
    pub id: String,
    pub index: String,
    pub title: String,
    pub date: String,
    pub topic: String,
    pub summary: String,
    #[serde(default)]
    pub content: Vec<String>,
    pub url: Option<String>,
    #[serde(default)]
    pub status_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Experience {
    pub period: String,
    pub role: String,
    pub organization: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogContent {
    Project(Project),
    Note(TechnicalNote),
}

pub const ALL_CATEGORY: &str = "__all__";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Id,
    En,
    Ja,
    Zh,
    Ko,
    Ru,
    Es,
    Pt,
    De,
    Fr,
}

impl Lang {
    pub const ALL: [Lang; 10] = [
        Lang::Id,
        Lang::En,
        Lang::Ja,
        Lang::Zh,
        Lang::Ko,
        Lang::Ru,
        Lang::Es,
        Lang::Pt,
        Lang::De,
        Lang::Fr,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Id => "ID",
            Lang::En => "EN",
            Lang::Ja => "JA",
            Lang::Zh => "ZH",
            Lang::Ko => "KO",
            Lang::Ru => "RU",
            Lang::Es => "ES",
            Lang::Pt => "PT",
            Lang::De => "DE",
            Lang::Fr => "FR",
        }
    }

    pub fn html_lang(self) -> &'static str {
        match self {
            Lang::Id => "id",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Zh => "zh-CN",
            Lang::Ko => "ko",
            Lang::Ru => "ru",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::De => "de",
            Lang::Fr => "fr",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::Id => "Bahasa Indonesia",
            Lang::En => "English",
            Lang::Ja => "日本語",
            Lang::Zh => "简体中文",
            Lang::Ko => "한국어",
            Lang::Ru => "Русский",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "ID" => Some(Lang::Id),
            "EN" => Some(Lang::En),
            "JA" => Some(Lang::Ja),
            "ZH" => Some(Lang::Zh),
            "KO" => Some(Lang::Ko),
            "RU" => Some(Lang::Ru),
            "ES" => Some(Lang::Es),
            "PT" => Some(Lang::Pt),
            "DE" => Some(Lang::De),
            "FR" => Some(Lang::Fr),
            _ => None,
        }
    }

    pub fn from_browser_tag(tag: &str) -> Option<Self> {
        let primary = tag
            .trim()
            .to_ascii_lowercase()
            .split(&['-', '_'][..])
            .next()
            .unwrap_or("")
            .to_string();
        match primary.as_str() {
            "id" | "in" => Some(Lang::Id),
            "en" => Some(Lang::En),
            "ja" => Some(Lang::Ja),
            "zh" => Some(Lang::Zh),
            "ko" => Some(Lang::Ko),
            "ru" => Some(Lang::Ru),
            "es" => Some(Lang::Es),
            "pt" => Some(Lang::Pt),
            "de" => Some(Lang::De),
            "fr" => Some(Lang::Fr),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadState<T> {
    Loading,
    Loaded(T),
    Error(String),
}

const MAX_URL_LEN: usize = 2048;
const MAX_EMAIL_LEN: usize = 254;
const MAX_EMAIL_LOCAL_LEN: usize = 64;

fn is_bidi_or_zero_width(ch: char) -> bool {
    matches!(
        ch,
        '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}'
    )
}

fn has_control_or_whitespace(value: &str) -> bool {
    value
        .chars()
        .any(|ch| ch.is_control() || ch.is_whitespace() || is_bidi_or_zero_width(ch))
}

pub fn sanitize_single_line(value: &str, max_chars: usize) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_control() && !is_bidi_or_zero_width(*ch))
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn safe_http_url(url: &Option<String>) -> Option<String> {
    url.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.len() > MAX_URL_LEN
            || has_control_or_whitespace(trimmed)
            || trimmed.contains('\\')
        {
            return None;
        }
        let rest = trimmed
            .strip_prefix("https://")
            .or_else(|| trimmed.strip_prefix("http://"))?;
        let authority = rest.split(&['/', '?', '#'][..]).next().unwrap_or("");
        // Reject userinfo (@) to avoid misleading host display.
        if authority.is_empty() || authority.contains('@') {
            return None;
        }
        let host = authority.split(':').next().unwrap_or("");
        if host.is_empty() || host.starts_with('.') || host.ends_with('.') || host.contains("..") {
            return None;
        }
        Some(trimmed.to_string())
    })
}

pub fn safe_media_url(url: &Option<String>) -> Option<String> {
    if let Some(http) = safe_http_url(url) {
        return Some(http);
    }
    url.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.len() > MAX_URL_LEN
            || has_control_or_whitespace(trimmed)
            || trimmed.contains('\\')
        {
            return None;
        }
        let is_local_abs =
            trimmed.starts_with('/') && !trimmed.starts_with("//") && !trimmed.contains("..");
        if is_local_abs {
            Some(trimmed.to_string())
        } else {
            None
        }
    })
}

pub fn is_valid_email(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_EMAIL_LEN
        || has_control_or_whitespace(trimmed)
    {
        return false;
    }
    // Reject delimiters that could alter mailto: headers or query parameters.
    if trimmed
        .chars()
        .any(|ch| matches!(ch, '?' | '&' | ',' | ';' | '#' | ':' | '<' | '>' | '"' | '\'' | '\\'))
    {
        return false;
    }
    let mut parts = trimmed.split('@');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(local), Some(domain), None) => {
            !local.is_empty()
                && local.len() <= MAX_EMAIL_LOCAL_LEN
                && !local.starts_with('.')
                && !local.ends_with('.')
                && !local.contains("..")
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !domain.contains("..")
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opt(s: &str) -> Option<String> {
        Some(s.to_string())
    }

    #[test]
    fn http_url_blocks_dangerous_schemes_and_spoofing() {
        assert!(safe_http_url(&opt("https://github.com/fakfekrill-glitch/")).is_some());
        assert!(safe_http_url(&opt("javascript:alert(1)")).is_none());
        assert!(safe_http_url(&opt("data:text/html,<script>alert(1)</script>")).is_none());
        assert!(safe_http_url(&opt("https://user@evil.example/")).is_none());
        assert!(safe_http_url(&opt("https://ok.example/\r\nX-Test:1")).is_none());
        assert!(safe_http_url(&opt("https://ok.example\\bad")).is_none());
    }

    #[test]
    fn media_url_blocks_traversal_and_backslash_redirects() {
        assert!(safe_media_url(&opt("/twilight-canal-bg.webp")).is_some());
        assert!(safe_media_url(&opt("//evil.example/x.png")).is_none());
        assert!(safe_media_url(&opt("/\\evil.example/x.png")).is_none());
        assert!(safe_media_url(&opt("/../etc/passwd")).is_none());
    }

    #[test]
    fn email_blocks_mailto_header_injection() {
        assert!(is_valid_email("daluraziq2@gmail.com"));
        assert!(!is_valid_email("daluraziq2@gmail.com?bcc=evil@example.com"));
        assert!(!is_valid_email("daluraziq2@gmail.com\r\nBcc:evil@example.com"));
        assert!(!is_valid_email("a..b@example.com"));
        assert!(!is_valid_email("a,b@example.com"));
    }

    #[test]
    fn sanitize_single_line_strips_controls_and_caps_len() {
        assert_eq!(sanitize_single_line("Hi\r\nThere\t!", 6), "HiTher");
        assert_eq!(sanitize_single_line("ab\u{202E}cd\u{200B}", 10), "abcd");
    }

    #[test]
    fn urls_and_email_reject_bidi_and_zero_width_spoofing() {
        assert!(safe_http_url(&opt("https://github.com/fakfekrill\u{202E}-glitch/")).is_none());
        assert!(safe_media_url(&opt("/profile\u{200B}.webp")).is_none());
        assert!(!is_valid_email("dalu\u{202E}@example.com"));
    }

    #[test]
    fn browser_tag_maps_supported_languages() {
        assert_eq!(Lang::from_browser_tag("ja-JP"), Some(Lang::Ja));
        assert_eq!(Lang::from_browser_tag("zh-Hans-CN"), Some(Lang::Zh));
        assert_eq!(Lang::from_browser_tag("id-ID"), Some(Lang::Id));
        assert_eq!(Lang::from_browser_tag("en_US"), Some(Lang::En));
        assert_eq!(Lang::from_browser_tag("pt-BR"), Some(Lang::Pt));
        assert_eq!(Lang::from_browser_tag("ar-SA"), None);
    }
}
