mod icons;
mod lines;
mod syntax;

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

use comrak::adapters::SyntaxHighlighterAdapter;
use comrak::html::{escape, write_opening_tag};

const COPY_BUTTON: &str = r#"<button class="copy-code" type="button" aria-label="Copy code" title="Copy code"><svg class="copy-icon" viewBox="0 0 16 16" aria-hidden="true"><g transform="translate(1 1)"><rect x="5" y="5" width="8" height="8" rx="1"></rect><path d="M3 11H2a1 1 0 0 1-1-1V2a1 1 0 0 1 1-1h8a1 1 0 0 1 1 1v1"></path></g></svg><svg class="copy-success" viewBox="0 0 16 16" aria-hidden="true"><path d="m2.5 8 3 3 8-8"></path></svg></button>"#;
const COLLAPSE_BUTTON: &str =
    r#"<button class="code-toggle" type="button" aria-expanded="false" hidden></button>"#;

#[derive(Default)]
pub struct Highlighter {
    syntax: syntax::Highlighter,
}

impl SyntaxHighlighterAdapter for Highlighter {
    fn write_highlighted(
        &self,
        output: &mut dyn fmt::Write,
        info: Option<&str>,
        code: &str,
    ) -> fmt::Result {
        let fence = Fence::parse(info);
        lines::write(output, &self.syntax, fence.language, code, fence.diff)
    }

    fn write_pre_tag(
        &self,
        output: &mut dyn fmt::Write,
        mut attributes: HashMap<&'static str, Cow<'_, str>>,
    ) -> fmt::Result {
        let mut language = None;
        let mut collapse = false;
        if let Some(info) = attributes.remove("lang") {
            let fence = Fence::parse(Some(info.as_ref()));
            if let Some(lang) = fence.language {
                let owned = lang.to_owned();
                attributes.insert("data-language", Cow::Owned(owned.clone()));
                language = Some(owned);
            }
            if fence.collapse {
                collapse = true;
                attributes.insert("data-collapsible", Cow::Borrowed(""));
                attributes.insert("data-collapsed", Cow::Borrowed(""));
            }
        }

        write_opening_tag(output, "pre", attributes)?;
        if let Some(lang) = language.as_deref() {
            output.write_str("<span class=\"code-lang\" data-label=\"")?;
            escape(output, lang)?;
            output.write_str("\" aria-hidden=\"true\">")?;
            output.write_str(icons::svg_for(lang))?;
            output.write_str("</span>")?;
        }
        output.write_str(COPY_BUTTON)?;
        if collapse {
            output.write_str(COLLAPSE_BUTTON)?;
        }
        Ok(())
    }

    fn write_code_tag(
        &self,
        output: &mut dyn fmt::Write,
        _attributes: HashMap<&'static str, Cow<'_, str>>,
    ) -> fmt::Result {
        output.write_str("<code>")
    }
}

struct Fence<'a> {
    language: Option<&'a str>,
    diff: bool,
    collapse: bool,
}

impl<'a> Fence<'a> {
    fn parse(info: Option<&'a str>) -> Self {
        let mut language = None;
        let mut diff = false;
        let mut collapse = false;

        for token in info
            .into_iter()
            .flat_map(|info| info.split(','))
            .map(str::trim)
            .filter(|token| !token.is_empty())
        {
            if token == "collapse" {
                collapse = true;
            } else if language.is_none() {
                language = Some(token);
            } else if token == "diff" {
                diff = true;
            }
        }

        Self {
            language,
            diff,
            collapse,
        }
    }
}

#[cfg(test)]
mod tests {
    use comrak::adapters::SyntaxHighlighterAdapter;

    use super::Highlighter;

    fn render(info: Option<&str>, code: &str) -> String {
        let highlighter = Highlighter::default();
        let mut html = String::new();
        highlighter
            .write_highlighted(&mut html, info, code)
            .unwrap();
        html
    }

    #[test]
    fn highlights_known_language_and_escapes_html() {
        let html = render(Some("Rust"), "let ok = a < b; // check\n");

        assert!(html.starts_with("<span class=\"code-line\">"));
        assert!(html.ends_with("</span>"));
        assert!(html.contains("<span class=\"tok-kwd\">let</span>"));
        assert!(html.contains("<span class=\"tok-cmnt\">// check</span>"));
        assert!(html.contains("&lt;"));
        assert!(!html.contains("< b"));
    }

    #[test]
    fn splits_multiline_tokens_per_line() {
        let html = render(Some("rust"), "/* one\ntwo */\n");
        let lines = html
            .split("<span class=\"code-line\">")
            .skip(1)
            .collect::<Vec<_>>();

        assert_eq!(lines.len(), 2);
        for line in lines {
            assert_eq!(line.matches("<span ").count(), 1);
            assert_eq!(line.matches("</span>").count(), 2);
        }
    }

    #[test]
    fn highlights_diff_fence_and_strips_markers() {
        let html = render(
            Some("ts,diff"),
            "-const a = 1;\n+const a = 2;\n@@ -1 +1 @@\n const b = 3;\n",
        );

        assert!(html.contains("<span class=\"code-line diff diff-del\">"));
        assert!(html.contains("<span class=\"code-line diff diff-add\">"));
        assert!(html.contains("<span class=\"code-line diff diff-header\">"));
        assert!(html.contains("<span class=\"code-line diff\">"));
        assert!(html.contains("<span class=\"tok-kwd\">const</span>"));
        assert!(!html.contains(">-const"));
        assert!(!html.contains(">+const"));
    }

    #[test]
    fn strips_crlf_line_endings() {
        let html = render(Some("rust"), "let x = 1;\r\n// hi\r\n");

        assert!(!html.contains('\r'));
        assert_eq!(html.matches("<span class=\"code-line\">").count(), 2);
    }

    #[test]
    fn falls_back_to_escaped_plain_text_without_grammar() {
        for info in [None, Some("unknown-lang")] {
            let html = render(info, "a < b & c\n");
            assert_eq!(html, "<span class=\"code-line\">a &lt; b &amp; c</span>");
        }
    }

    #[test]
    fn parses_collapse_fence_modifier_and_emits_toggle() {
        use std::borrow::Cow;
        use std::collections::HashMap;

        let highlighter = Highlighter::default();
        let mut html = String::new();
        let mut attrs = HashMap::from([("lang", Cow::Borrowed("ts,diff,collapse"))]);
        highlighter.write_pre_tag(&mut html, attrs).unwrap();

        assert!(html.contains("data-language=\"ts\""));
        assert!(html.contains("class=\"code-lang\" data-label=\"ts\""));
        assert!(html.contains("class=\"code-lang-icon\""));
        assert!(html.contains("data-collapsible=\"\""));
        assert!(html.contains("data-collapsed=\"\""));
        assert!(html.contains("class=\"code-toggle\""));

        let mut plain = String::new();
        attrs = HashMap::from([("lang", Cow::Borrowed("collapse"))]);
        highlighter.write_pre_tag(&mut plain, attrs).unwrap();
        assert!(!plain.contains("data-language="));
        assert!(plain.contains("data-collapsible=\"\""));

        let mut normal = String::new();
        attrs = HashMap::from([("lang", Cow::Borrowed("rust"))]);
        highlighter.write_pre_tag(&mut normal, attrs).unwrap();
        assert!(!normal.contains("data-collapsible"));
        assert!(!normal.contains("code-toggle"));
    }
}
