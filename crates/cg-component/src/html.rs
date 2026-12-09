use std::borrow::Cow;

use laravel::view::Html;

/// Escapes text the way PHP's `e()` does (`htmlspecialchars` with `ENT_QUOTES`), so attribute
/// values and labels come out byte-for-byte like the Blade templates...
#[must_use]
pub fn escape(text: &str) -> Cow<'_, str> {
    if !text.contains(['&', '<', '>', '"', '\'']) {
        return Cow::Borrowed(text);
    }

    let mut escaped = String::with_capacity(text.len() + 8);
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#039;"),
            other => escaped.push(other),
        }
    }

    Cow::Owned(escaped)
}

/// A component's text content: plain text is escaped, `Html` is trusted markup written as is.
#[derive(Clone, Debug)]
pub enum Content {
    Text(String),
    Html(Html),
}

impl Content {
    #[must_use]
    pub fn to_markup(&self) -> Cow<'_, str> {
        match self {
            Self::Text(text) => escape(text),
            Self::Html(html) => Cow::Borrowed(html.as_str()),
        }
    }

    #[must_use]
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Html(_) => None,
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Text(text) => text.is_empty(),
            Self::Html(html) => html.as_str().is_empty(),
        }
    }

    pub fn write_html(&self, html: &mut String) {
        html.push_str(&self.to_markup());
    }
}

/// Validates a safe URL for general navigation links (relative, `http`, `https`, `mailto`, `tel`).
#[must_use]
pub fn safe_link_url(url: &str) -> bool {
    safe_url_matches(url, &["http", "https", "mailto", "tel"])
}

/// Validates a safe URL for media sources (`img`, `audio`, `video`, relative or `http`/`https`).
#[must_use]
pub fn safe_media_url(url: &str) -> bool {
    safe_http_url(url)
}

/// Validates a safe URL for forms, pagination, sorting, and actions (relative or `http`/`https`).
#[must_use]
pub fn safe_http_url(url: &str) -> bool {
    safe_url_matches(url, &["http", "https"])
}

fn safe_url_matches(url: &str, schemes: &[&str]) -> bool {
    if url.is_empty() {
        return true;
    }
    if url != url.trim() || url.bytes().any(|b| b <= 0x20 || b == 0x7F || b == b'\\') {
        return false;
    }
    if url.starts_with('/') || url.starts_with('#') || url.starts_with('?') {
        return true;
    }
    // RFC 3986 scheme check before the first `/`, `?`, or `#`.
    let head = url.split(['/', '?', '#']).next().unwrap_or(url);
    match head.split_once(':') {
        None => true,
        Some((scheme, _)) => {
            !scheme.is_empty()
                && scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
                && schemes.iter().any(|allowed| scheme.eq_ignore_ascii_case(allowed))
        }
    }
}

/// Validates an HTML ID (`^[A-Za-z][A-Za-z0-9_:.-]*$`).
#[must_use]
pub fn is_valid_html_id(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '.' | '-'))
}

/// Produces a lowercase ASCII slug like Laravel `Str::slug` for field/component IDs.
#[must_use]
pub fn slug(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut prev_dash = true;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

impl From<&str> for Content {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Content {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<Html> for Content {
    fn from(html: Html) -> Self {
        Self::Html(html)
    }
}
