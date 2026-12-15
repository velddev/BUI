//! The one trait a framework implements to be painted into.

use std::rc::Rc;

use crate::font::Font;
use crate::geom::{Rect, Rgba};

/// Something small that moves on its own (a loader, a breathing dot): a
/// framework repaints just its rectangle when it is due, without drawing the
/// rest of the view again.
pub trait Moving {
    /// Draw the current look into `r` (the sink's coordinates).
    fn paint(&self, r: Rect, sink: &mut dyn PaintSink);
    /// Milliseconds until the look changes again (`focused`: the window
    /// has the keys; a calmer pace may do without); None: it stands still.
    fn next_frame_ms(&self, focused: bool) -> Option<u32>;
    /// The most items one look draws, so a later look fits where the first was.
    fn most_items(&self) -> usize {
        0
    }
}

/// Where a view paints. Coordinates are logical pixels relative to the
/// view's top-left; the sink adds its origin. Implemented once per
/// framework.
pub trait PaintSink {
    /// A filled rectangle.
    fn fill(&mut self, r: Rect, c: Rgba);
    /// A rectangle's border, drawn inside it.
    fn stroke(&mut self, r: Rect, c: Rgba, width: f32);
    /// A rounded filled rectangle.
    fn round(&mut self, r: Rect, radius: f32, c: Rgba);
    /// A straight line.
    fn line(&mut self, a: (f32, f32), b: (f32, f32), c: Rgba, width: f32);
    /// Text starting at `x`, its line box vertically centered on `cy`.
    fn text(&mut self, x: f32, cy: f32, text: &str, size: f32, c: Rgba);
    /// The width of `text` at `size`.
    fn text_width(&mut self, text: &str, size: f32) -> f32;
    /// [`PaintSink::text`] in `font`. The default draws it regular, for
    /// frameworks with one face.
    fn text_font(&mut self, x: f32, cy: f32, text: &str, size: f32, font: Font, c: Rgba) {
        let _ = font;
        self.text(x, cy, text, size, c);
    }
    /// [`PaintSink::text_width`] in `font` (what [`PaintSink::text_font`] draws).
    fn text_width_font(&mut self, text: &str, size: f32, font: Font) -> f32 {
        let _ = font;
        self.text_width(text, size)
    }
    /// Run `f` with drawing restricted to `r` (intersected with any clip in
    /// force). It receives the sink to draw into, which may be a different
    /// object than `self` (a framework scopes its clip with a closure).
    fn clipped(&mut self, r: Rect, f: &mut dyn FnMut(&mut dyn PaintSink));
    /// An image file (a path) covering `r` (CSS `object-fit: cover`). Views
    /// call it only for what is on screen, so only visible images load; a
    /// framework decodes asynchronously and shows it when ready (blenderui:
    /// the kit's image loader). The default is a placeholder, for frameworks
    /// without images.
    fn image(&mut self, r: Rect, src: &str) {
        let _ = src;
        self.round(r, 4.0, Rgba::new(0.5, 0.5, 0.5, 0.25));
    }
    /// [`PaintSink::image`] with the image's corners rounded by `radius`.
    /// The default draws it square.
    fn image_round(&mut self, r: Rect, radius: f32, src: &str) {
        let _ = radius;
        self.image(r, src);
    }
    /// `moving` in `r`, repainted on its own when it is due where the
    /// framework can; the default draws its current look once.
    fn live(&mut self, r: Rect, moving: Rc<dyn Moving>) {
        moving.paint(r, &mut Through(self));
    }
}

/// Any sink, sized, so a default method can hand it on as `dyn PaintSink`.
struct Through<'a, S: PaintSink + ?Sized>(&'a mut S);

impl<S: PaintSink + ?Sized> PaintSink for Through<'_, S> {
    fn fill(&mut self, r: Rect, c: Rgba) {
        self.0.fill(r, c);
    }
    fn stroke(&mut self, r: Rect, c: Rgba, width: f32) {
        self.0.stroke(r, c, width);
    }
    fn round(&mut self, r: Rect, radius: f32, c: Rgba) {
        self.0.round(r, radius, c);
    }
    fn line(&mut self, a: (f32, f32), b: (f32, f32), c: Rgba, width: f32) {
        self.0.line(a, b, c, width);
    }
    fn text(&mut self, x: f32, cy: f32, text: &str, size: f32, c: Rgba) {
        self.0.text(x, cy, text, size, c);
    }
    fn text_width(&mut self, text: &str, size: f32) -> f32 {
        self.0.text_width(text, size)
    }
    fn text_font(&mut self, x: f32, cy: f32, text: &str, size: f32, font: Font, c: Rgba) {
        self.0.text_font(x, cy, text, size, font, c);
    }
    fn text_width_font(&mut self, text: &str, size: f32, font: Font) -> f32 {
        self.0.text_width_font(text, size, font)
    }
    fn clipped(&mut self, r: Rect, f: &mut dyn FnMut(&mut dyn PaintSink)) {
        self.0.clipped(r, f);
    }
    fn image(&mut self, r: Rect, src: &str) {
        self.0.image(r, src);
    }
    fn image_round(&mut self, r: Rect, radius: f32, src: &str) {
        self.0.image_round(r, radius, src);
    }
    fn live(&mut self, r: Rect, moving: Rc<dyn Moving>) {
        self.0.live(r, moving);
    }
}
