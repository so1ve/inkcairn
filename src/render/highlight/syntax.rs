use std::fmt;

use comrak::html::escape;
use limn::{Registry, Token, TokenKind, lang, split_lines, tokenize};

pub struct Highlighter {
    registry: &'static Registry,
}

impl Default for Highlighter {
    fn default() -> Self {
        Self {
            registry: lang::all(),
        }
    }
}

impl Highlighter {
    pub fn highlight(&self, language: Option<&str>, code: &str) -> Option<Vec<Vec<Token>>> {
        let grammar = self.registry.lookup(language?)?;
        let tokens = tokenize(code, Some(grammar), Some(self.registry));

        Some(split_lines(code, &tokens))
    }

    /// Writes one line of tokens. Each non-plain token gets a `tok-<kind>`
    /// class, so the theme stylesheet owns the syntax colors.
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
            if token.kind == TokenKind::Plain {
                escape(output, text)?;
            } else {
                write!(output, "<span class=\"tok-{}\">", token.kind.as_str())?;
                escape(output, text)?;
                output.write_str("</span>")?;
            }
        }

        Ok(())
    }
}
