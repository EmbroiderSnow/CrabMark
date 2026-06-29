use std::{path::Path, process::Command};

pub fn open_url(url: &str) -> std::io::Result<()> {
    let mut command = opener_command(url);
    command.spawn().map(|_| ())
}

pub fn resolve_url(raw: &str, markdown_path: &Path) -> String {
    if has_scheme(raw) || raw.starts_with("mailto:") || raw.starts_with('#') {
        return raw.to_string();
    }
    let path = Path::new(raw);
    if path.is_absolute() {
        return path.to_string_lossy().into_owned();
    }
    markdown_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(path)
        .to_string_lossy()
        .into_owned()
}

fn has_scheme(raw: &str) -> bool {
    raw.find(':').is_some_and(|idx| {
        raw[..idx]
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'))
    })
}

fn opener_command(url: &str) -> Command {
    #[cfg(target_os = "macos")]
    {
        let mut command = Command::new("open");
        command.arg(url);
        command
    }

    #[cfg(target_os = "windows")]
    {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", "", url]);
        command
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let mut command = Command::new("xdg-open");
        command.arg(url);
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_urls_against_markdown_file() {
        let resolved = resolve_url("assets/img.png", Path::new("/tmp/docs/readme.md"));
        assert_eq!(resolved, "/tmp/docs/assets/img.png");
    }

    #[test]
    fn leaves_absolute_urls_unchanged() {
        assert_eq!(
            resolve_url("https://example.com", Path::new("/tmp/docs/readme.md")),
            "https://example.com"
        );
    }
}
