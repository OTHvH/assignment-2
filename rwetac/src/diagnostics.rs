use logos::Span;
use std::io::{self, IsTerminal, Write};

use crate::source_map::SourceMap;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Debug)]
pub struct Label {
    pub span: Span,
    pub message: String,
}

#[derive(Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub primary: Label,
    pub secondary: Vec<Label>,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn render(
        &self,
        source: &SourceMap,
        filename: &str,
        color: bool,
    ) -> String {
        let (severity, ansi) = match self.severity {
            Severity::Error => ("error", "\x1b[1;31m"),
            Severity::Warning => ("warning", "\x1b[1;33m"),
            Severity::Note => ("note", "\x1b[1;36m"),
        };

        let (style, reset) = if color {
            (ansi, "\x1b[0m")
        } else {
            ("", "")
        };

        let mut output =
            format!("{style}{severity}: {}{reset}\n", self.message);

        output.push_str(&self.primary.render(source, filename, '^'));

        for label in &self.secondary {
            output.push_str(&label.render(source, filename, '-'));
        }

        if let Some(help) = &self.help {
            output.push_str(&format!("help: {help}\n"));
        }

        output
    }

    pub fn emit(&self, source: &SourceMap, filename: &str) -> io::Result<()> {
        let stdout = io::stdout();
        let color = stdout.is_terminal();
        let rendered = self.render(source, filename, color);

        let mut output = stdout.lock();
        output.write_all(rendered.as_bytes())?;
        output.flush()
    }
}

impl Label {
    fn render(&self, source: &SourceMap, filename: &str, marker: char) -> String {
        let (first_line, column) = source.get_line_column(self.span.start);
        let last_byte = self.span.end.saturating_sub(1).max(self.span.start);
        let (last_line, _) = source.get_line_column(last_byte);
        let gutter_width = last_line.to_string().len();

        let mut output = format!(" --> {filename}:{first_line}:{column}\n");

        for line in first_line..=last_line {
            let Some((line_start, text)) = source.get_line(line) else {
                continue;
            };

            let start = self.span.start.saturating_sub(line_start).min(text.len());
            let end = self.span.end.saturating_sub(line_start).min(text.len());

            let Some(prefix) = text.get(..start) else {
                continue;
            };
            let Some(highlight) = text.get(start..end) else {
                continue;
            };

            let padding = " ".repeat(prefix.chars().count());
            let underline = marker.to_string().repeat(highlight.chars().count().max(1));

            output.push_str(&format!("{:width$} |\n", "", width = gutter_width));
            output.push_str(&format!("{line:>gutter_width$} | {text}\n"));
            output.push_str(&format!(
                "{:width$} | {padding}{underline}",
                "",
                width = gutter_width
            ));

            if line == last_line {
                output.push_str(&format!(" {}", self.message));
            }

            output.push('\n');
        }

        output
    }
}