//! Redaction of technical details before they reach the UI.
//!
//! The details panel must be safe to paste into a chat (spec FR-023): URL query strings,
//! cookie-like header values and the user's home folder are masked.

/// Header names whose values are always masked.
const SECRET_HEADERS: [&str; 4] = [
    "cookie",
    "set-cookie",
    "authorization",
    "proxy-authorization",
];

/// Characters that end a URL inside running text.
const URL_END: [char; 7] = ['"', '\'', '<', '>', ')', ']', '}'];

/// Masks secrets and personal paths in `input`. `home` is the user's home folder, if known.
pub fn redact(input: &str, home: Option<&str>) -> String {
    let without_headers = mask_header_lines(input);
    let without_home = match home.filter(|folder| !folder.is_empty()) {
        Some(folder) => {
            let slashed = folder.replace('\\', "/");
            let once = replace_ignoring_case(&without_headers, folder, "~");
            replace_ignoring_case(&once, &slashed, "~")
        }
        None => without_headers,
    };
    mask_urls(&without_home)
}

/// Replaces the value of secret header lines with a marker.
fn mask_header_lines(input: &str) -> String {
    input
        .split('\n')
        .map(|line| {
            let (body, carriage_return) = match line.strip_suffix('\r') {
                Some(body) => (body, "\r"),
                None => (line, ""),
            };
            match body.split_once(':') {
                Some((name, _))
                    if SECRET_HEADERS.contains(&name.trim().to_ascii_lowercase().as_str()) =>
                {
                    format!("{name}: <redacted>{carriage_return}")
                }
                _ => line.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Replaces every ASCII-case-insensitive occurrence of `needle` with `replacement`.
fn replace_ignoring_case(text: &str, needle: &str, replacement: &str) -> String {
    if needle.is_empty() {
        return text.to_owned();
    }
    // ASCII lowercasing keeps byte offsets identical to the original text.
    let lowered_text = text.to_ascii_lowercase();
    let lowered_needle = needle.to_ascii_lowercase();
    let mut output = String::with_capacity(text.len());
    let mut position = 0;
    while let Some(found) = lowered_text[position..].find(&lowered_needle) {
        let start = position + found;
        output.push_str(&text[position..start]);
        output.push_str(replacement);
        position = start + needle.len();
    }
    output.push_str(&text[position..]);
    output
}

/// Masks the query string (or fragment) of every `http(s)` URL in the text.
fn mask_urls(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut position = 0;
    while position < text.len() {
        let rest = &text[position..];
        let next = ["https://", "http://"]
            .iter()
            .filter_map(|scheme| rest.find(scheme))
            .min();
        let Some(offset) = next else {
            output.push_str(rest);
            break;
        };
        output.push_str(&rest[..offset]);
        let url_start = position + offset;
        let url_rest = &text[url_start..];
        let url_len = url_rest
            .find(|c: char| c.is_whitespace() || URL_END.contains(&c))
            .unwrap_or(url_rest.len());
        output.push_str(&mask_one_url(&url_rest[..url_len]));
        position = url_start + url_len;
    }
    output
}

/// Masks the query or fragment of a single URL.
fn mask_one_url(url: &str) -> String {
    match url.find(['?', '#']) {
        Some(index) => format!("{}{}<redacted>", &url[..index], &url[index..=index]),
        None => url.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::redact;

    #[test]
    fn masks_the_query_string_of_a_url() {
        let out = redact(
            "GET https://host.example/watch?v=abc&token=secret failed",
            None,
        );
        assert_eq!(out, "GET https://host.example/watch?<redacted> failed");
    }

    #[test]
    fn masks_a_fragment_when_there_is_no_query() {
        let out = redact("see http://host.example/page#access=secret now", None);
        assert_eq!(out, "see http://host.example/page#<redacted> now");
    }

    #[test]
    fn keeps_a_url_without_query_or_fragment() {
        let text = "fetching https://host.example/a/b.json done";
        assert_eq!(redact(text, None), text);
    }

    #[test]
    fn masks_every_url_in_the_text() {
        let out = redact("a https://x.example/?k=1 b https://y.example/?k=2", None);
        assert_eq!(
            out,
            "a https://x.example/?<redacted> b https://y.example/?<redacted>"
        );
    }

    #[test]
    fn stops_the_url_at_a_quote_or_bracket() {
        let out = redact(
            "url 'https://x.example/p?s=1' and (https://y.example/q?s=2)",
            None,
        );
        assert_eq!(
            out,
            "url 'https://x.example/p?<redacted>' and (https://y.example/q?<redacted>)"
        );
    }

    #[test]
    fn masks_cookie_and_authorization_headers_in_any_case() {
        let input =
            "Cookie: sid=abc; theme=dark\nSet-Cookie: id=1\nauthorization: Bearer xyz\nok line";
        let out = redact(input, None);
        assert_eq!(
            out,
            "Cookie: <redacted>\nSet-Cookie: <redacted>\nauthorization: <redacted>\nok line"
        );
    }

    #[test]
    fn replaces_the_home_folder_in_both_slash_styles_and_any_case() {
        let home = r"C:\Users\Someone";
        let out = redact(
            r"open c:\users\someone\Videos\a.mp4 and C:/Users/Someone/x",
            Some(home),
        );
        assert_eq!(out, r"open ~\Videos\a.mp4 and ~/x");
    }

    #[test]
    fn leaves_text_alone_when_there_is_nothing_to_hide() {
        let text = "ERROR: Video unavailable\nsecond line";
        assert_eq!(redact(text, Some(r"C:\Users\Someone")), text);
    }

    #[test]
    fn an_empty_home_folder_is_ignored() {
        assert_eq!(redact("abc", Some("")), "abc");
    }
}
