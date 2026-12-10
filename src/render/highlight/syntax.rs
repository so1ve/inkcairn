use std::fmt;

use comrak::html::escape;
use limn::theme::{GITHUB_DARK, GITHUB_LIGHT, Theme};
use limn::{Registry, Token, TokenKind, lang, split_lines, tokenize};

pub struct Highlighter {
    registry: &'static Registry,
    light_theme: &'static Theme,
    dark_theme: &'static Theme,
}

impl Default for Highlighter {
    fn default() -> Self {
        Self {
            registry: lang::all(),
            light_theme: &GITHUB_LIGHT,
            dark_theme: &GITHUB_DARK,
        }
    }
}

impl Highlighter {
    pub fn highlight(&self, language: Option<&str>, code: &str) -> Option<Vec<Vec<Token>>> {
        let grammar = self.registry.lookup(language?)?;
        let tokens = tokenize(code, Some(grammar), Some(self.registry));

        Some(split_lines(code, &tokens))
    }

    pub fn write_line(
        &self,
        output: &mut dyn fmt::Write,
        source: &str,
        tokens: &[Token],
        line_end: usize,
    ) -> fmt::Result {
        for token in tokens {
            let start = (token.start as usize).min(line_end);
            let end = (token.end as usize).min(line_end);
            if start >= end {
                continue;
            }

            let text = &source[start..end];
            let style = InlineStyle {
                light: &self.light_theme.tokens[token.kind.index()].hex,
                dark: &self.dark_theme.tokens[token.kind.index()].hex,
                italic: token.kind == TokenKind::Comment,
            };

            if style.is_empty() {
                escape(output, text)?;
            } else {
                write!(output, "<span style=\"{style}\">")?;
                escape(output, text)?;
                output.write_str("</span>")?;
            }
        }

        Ok(())
    }
}

struct InlineStyle {
    light: &'static str,
    dark: &'static str,
    italic: bool,
}

impl InlineStyle {
    const fn is_empty(&self) -> bool {
        self.light.is_empty() && self.dark.is_empty() && !self.italic
    }
}

impl fmt::Display for InlineStyle {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.light.is_empty(), self.dark.is_empty()) {
            (false, false) if self.light == self.dark => {
                write!(output, "color:{};", self.light)?;
            }
            (false, false) => {
                write!(output, "color:light-dark({},{});", self.light, self.dark)?;
            }
            (false, true) => write!(output, "color:{};", self.light)?,
            (true, false) => write!(output, "color:{};", self.dark)?,
            (true, true) => {}
        }
        if self.italic {
            output.write_str("font-style:italic;")?;
        }

        Ok(())
    }
}
