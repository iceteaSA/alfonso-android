//! What kind of thing a row is about, and the short word for its type.

use std::sync::Arc;

/// What kind of thing it is. It decides the symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Markdown.
    Markdown,
    /// Other text.
    Text,
    /// A picture.
    Picture,
    /// A PDF.
    Pdf,
    /// A video.
    Video,
    /// A change of code.
    CodeChange,
    /// An address on the web.
    Link,
    /// Anything else.
    Other,
}

/// The type of a file in one word, for the second line of its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortType {
    /// "Markdown".
    Markdown,
    /// "Text".
    Text,
    /// "Image".
    Image,
    /// "Video".
    Video,
    /// "Diff".
    Diff,
    /// "File".
    File,
    /// A name that is the same in every language, shown as it is: "PNG", "JPEG", "MOV".
    Named(Arc<str>),
}

/// A type without what stands behind it: `text/html; charset=utf-8`.
fn bare(mime: Option<&str>) -> String {
    let bare = mime.unwrap_or_default().split(';').next();
    bare.unwrap_or_default().trim().to_ascii_lowercase()
}

/// What stands behind the last point of a name. A name that is nothing but an ending has none.
fn ending(name: &str) -> Option<&str> {
    let (stem, ending) = name.rsplit_once('.')?;
    (!stem.is_empty()).then_some(ending)
}

impl Kind {
    /// By the ending of a name.
    pub(crate) fn of_a_name(name: &str) -> Self {
        let ending = ending(name).unwrap_or_default().to_ascii_lowercase();
        match &*ending {
            "md" | "markdown" | "mdown" | "mkd" => Self::Markdown,
            "txt" | "text" | "log" | "json" | "jsonl" | "yaml" | "yml" | "toml" | "csv" | "tsv"
            | "xml" | "html" | "htm" => Self::Text,
            "png" | "jpg" | "jpeg" | "gif" | "heic" | "heif" | "webp" | "tif" | "tiff" | "bmp" => {
                Self::Picture
            }
            "pdf" => Self::Pdf,
            "mp4" | "mov" | "m4v" | "webm" => Self::Video,
            "diff" | "patch" => Self::CodeChange,
            _ => Self::Other,
        }
    }

    /// By its type, and by its name where that says nothing.
    pub(crate) fn of_a_file(mime: Option<&str>, name: &str) -> Self {
        let mime = bare(mime);
        match &*mime {
            "text/markdown" | "text/x-markdown" => return Self::Markdown,
            "application/pdf" => return Self::Pdf,
            "text/x-diff" | "text/x-patch" => return Self::CodeChange,
            "application/json"
            | "application/x-ndjson"
            | "application/yaml"
            | "application/xml" => return Self::Text,
            _ => {}
        }
        let by_its_name = Self::of_a_name(name);
        match mime.split_once('/').map(|(first, _)| first) {
            Some("image") => Self::Picture,
            Some("video") => Self::Video,
            // Whoever has saved it needn't have known that it's Markdown.
            Some("text") if by_its_name == Self::Markdown => Self::Markdown,
            Some("text") => Self::Text,
            _ => by_its_name,
        }
    }
}

/// Whether it's a page of the web.
pub(crate) fn is_a_web_page(mime: Option<&str>) -> bool {
    bare(mime) == "text/html"
}

impl ShortType {
    pub(crate) fn of(mime: Option<&str>, name: &str, kind: Kind) -> Self {
        let mime = bare(mime);
        match &*mime {
            "text/markdown" | "text/x-markdown" => return Self::Markdown,
            "text/plain" => return Self::Text,
            "image/jpeg" => return Self::Named("JPEG".into()),
            "video/quicktime" => return Self::Named("MOV".into()),
            // "MP4" would read as a video, and nobody calls the other one "MPEG".
            "audio/mp4" => return Self::Named("M4A".into()),
            "audio/mpeg" => return Self::Named("MP3".into()),
            _ => {}
        }
        let is_short = |word: &&str| {
            (1..=4).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_alphanumeric())
        };
        let second = mime.split_once('/').map(|(_, second)| second);
        let word = second.filter(is_short);
        if let Some(word) = word.or_else(|| ending(name).filter(is_short)) {
            return Self::Named(word.to_ascii_uppercase().into());
        }
        match kind {
            Kind::Markdown => Self::Markdown,
            Kind::Text => Self::Text,
            Kind::Picture => Self::Image,
            Kind::Pdf => Self::Named("PDF".into()),
            Kind::Video => Self::Video,
            Kind::CodeChange => Self::Diff,
            Kind::Link | Kind::Other => Self::File,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_type_decides_and_the_name_where_it_says_nothing() {
        let nothing = Some("application/octet-stream");
        let named = |word: &str| ShortType::Named(word.into());
        let all = [
            (
                Some("text/markdown"),
                "plan",
                Kind::Markdown,
                ShortType::Markdown,
            ),
            (
                Some("text/plain"),
                "plan.md",
                Kind::Markdown,
                ShortType::Text,
            ),
            (
                Some("text/plain; charset=utf-8"),
                "a",
                Kind::Text,
                ShortType::Text,
            ),
            (Some("text/html"), "report", Kind::Text, named("HTML")),
            (Some("TEXT/CSV"), "table", Kind::Text, named("CSV")),
            (Some("image/png"), "a.md", Kind::Picture, named("PNG")),
            (Some("image/jpeg"), "a", Kind::Picture, named("JPEG")),
            (Some("image/svg+xml"), "a.svg", Kind::Picture, named("SVG")),
            (Some("image/svg+xml"), "a", Kind::Picture, ShortType::Image),
            (Some("video/quicktime"), "a.mp4", Kind::Video, named("MOV")),
            (Some("audio/mp4"), "a", Kind::Other, named("M4A")),
            (Some("audio/mpeg"), "a", Kind::Other, named("MP3")),
            (Some("audio/ogg"), "a", Kind::Other, named("OGG")),
            (Some("video/x-matroska"), "a", Kind::Video, ShortType::Video),
            (Some("application/pdf"), "a.txt", Kind::Pdf, named("PDF")),
            (
                Some("text/x-diff"),
                "change",
                Kind::CodeChange,
                ShortType::Diff,
            ),
            (Some("application/zip"), "a", Kind::Other, named("ZIP")),
            (nothing, "photo.HEIC", Kind::Picture, named("HEIC")),
            (nothing, "all.the.numbers", Kind::Other, ShortType::File),
            (nothing, ".md", Kind::Other, ShortType::File),
            (None, "notes.markdown", Kind::Markdown, ShortType::Markdown),
            (None, "film.webm", Kind::Video, named("WEBM")),
            (None, "", Kind::Other, ShortType::File),
        ];
        for (mime, name, kind, short) in all {
            assert_eq!(Kind::of_a_file(mime, name), kind, "{mime:?} {name}");
            assert_eq!(ShortType::of(mime, name, kind), short, "{mime:?} {name}");
        }
    }
}
