use std::{
    env, fs,
    path::{Path, PathBuf},
};

use crate::layout::RenderImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    Kitty,
    Iterm2,
}

pub fn detect_terminal_image_protocol() -> Option<ImageProtocol> {
    let term = env::var("TERM").unwrap_or_default();
    let term_program = env::var("TERM_PROGRAM").unwrap_or_default();
    if env::var_os("KITTY_WINDOW_ID").is_some() || term.contains("xterm-kitty") {
        return Some(ImageProtocol::Kitty);
    }
    if matches!(term_program.as_str(), "iTerm.app" | "WezTerm") {
        return Some(ImageProtocol::Iterm2);
    }
    None
}

pub fn render_image_for_terminal(image: &RenderImage, base_dir: Option<&Path>) -> Option<String> {
    let protocol = detect_terminal_image_protocol()?;
    render_image_escape(image, base_dir, protocol)
}

pub fn render_image_escape(
    image: &RenderImage,
    base_dir: Option<&Path>,
    protocol: ImageProtocol,
) -> Option<String> {
    if is_remote_url(&image.url) || image.url.is_empty() {
        return None;
    }
    let path = resolve_image_path(&image.url, base_dir);
    if !path.is_file() {
        return None;
    }
    match protocol {
        ImageProtocol::Kitty => Some(format!(
            "\x1b_Ga=T,t=f;{}\x1b\\",
            base64_encode(path.to_string_lossy().as_bytes())
        )),
        ImageProtocol::Iterm2 => {
            let bytes = fs::read(&path).ok()?;
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy())
                .unwrap_or_else(|| "image".into());
            Some(format!(
                "\x1b]1337;File=name={};inline=1:{}\x07",
                base64_encode(name.as_bytes()),
                base64_encode(&bytes)
            ))
        }
    }
}

fn resolve_image_path(url: &str, base_dir: Option<&Path>) -> PathBuf {
    let path = Path::new(url);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base_dir.unwrap_or_else(|| Path::new(".")).join(path)
    }
}

fn is_remote_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://") || url.starts_with("data:")
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);

        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0b0000_0011) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(((b1 & 0b0000_1111) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(b2 & 0b0011_1111) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"a"), "YQ==");
        assert_eq!(base64_encode(b"abc"), "YWJj");
    }

    #[test]
    fn renders_kitty_file_escape_for_local_image() {
        let dir = tempfile::tempdir().unwrap();
        let image_path = dir.path().join("pixel.png");
        fs::write(&image_path, b"not really a png").unwrap();
        let image = RenderImage {
            alt: "pixel".to_string(),
            url: "pixel.png".to_string(),
        };
        let escape = render_image_escape(&image, Some(dir.path()), ImageProtocol::Kitty).unwrap();
        assert!(escape.starts_with("\x1b_Ga=T,t=f;"));
        assert!(escape.ends_with("\x1b\\"));
    }

    #[test]
    fn skips_remote_images() {
        let image = RenderImage {
            alt: "remote".to_string(),
            url: "https://example.com/image.png".to_string(),
        };
        assert!(render_image_escape(&image, None, ImageProtocol::Kitty).is_none());
    }
}
