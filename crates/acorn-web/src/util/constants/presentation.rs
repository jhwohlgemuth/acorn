//! Slide preview and presentation file names.

/// Longest file name without its extension; `acornDownload` cuts a name at 100 characters.
pub const MAX_STEM_CHARACTERS: usize = 95;
/// Stands for a diagram that is not drawn yet in a slide preview.
pub const PREVIEW_DIAGRAM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="640" height="300" viewBox="0 0 640 300"><g fill="#e3ece6" stroke="#4b6355" stroke-width="6"><path d="M210 150h220" /><rect x="30" y="90" width="180" height="120" rx="12"/><rect x="430" y="90" width="180" height="120" rx="12"/></g></svg>"##;
/// Widest photo in a slide preview, in pixels: enough for its place in a thumbnail on a dense display.
pub const PREVIEW_IMAGE_WIDTH: u32 = 480;
