/// Convert HTML to Markdown.
pub fn html_to_markdown(html: &str) -> String {
    htmd::convert(html).unwrap_or_else(|_| {
        // Fallback: strip tags and return plain text
        html.replace("<p>", "\n\n")
            .replace("</p>", "")
            .replace("<br>", "\n")
            .replace("<br/>", "\n")
            .replace("<br />", "\n")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_html_to_md() {
        let html = "<h1>Title</h1><p>Hello <strong>world</strong></p>";
        let md = html_to_markdown(html);
        assert!(md.contains("Title"));
        assert!(md.contains("Hello"));
    }

    #[test]
    fn test_empty_html() {
        let md = html_to_markdown("");
        assert!(md.is_empty());
    }
}
