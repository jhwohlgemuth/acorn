//! Image captions, drone renders and the full-screen slideshow.

/// Longest `meta.media` caption RAD accepts.
pub const CAPTION_LIMIT: usize = 100;
/// Element ID of the full-screen button over the drawer's images, refocused when the slideshow closes.
pub const EXPAND_ID: &str = "details-images-expand";
/// Element ID wrapping the drawer's inline image carousel, read for the image to open full screen.
pub const IMAGES_ID: &str = "details-images";
/// File name prefix of a chosen drone render, so choosing again replaces it instead of adding another.
pub const RENDER_PREFIX: &str = "acorn-render-";
/// Render views a project can use, in the order the picker offers them.
pub const RENDER_VIEWS: [&str; 2] = ["front", "top"];
/// Element ID of the full-screen image overlay, focused when it opens so keyboard controls work at once.
pub const SLIDESHOW_ID: &str = "image-slideshow";
