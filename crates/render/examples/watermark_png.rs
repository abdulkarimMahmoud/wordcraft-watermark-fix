//! Renders one page with a watermark to a PNG (validation only).
use wordcraft_doc::{Document, Watermark};
use wordcraft_layout::{LayoutCache, LayoutOptions, layout};
use wordcraft_render::{RenderOptions, render_page};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = args.get(1).cloned().unwrap_or_else(|| "مسودة".to_string());
    let out = args.get(2).cloned().unwrap_or_else(|| "/tmp/wm.png".to_string());
    let font = args.get(3).cloned().unwrap_or_else(|| "Aptos".to_string());
    let mut doc = Document::from_text("Hello world.\nمرحبا بالعالم");
    doc.settings.watermark =
        Some(Watermark { text, font, diagonal: true, semitransparent: false, ..Default::default() });
    let mut cache = LayoutCache::new();
    let l = layout(&doc, &mut cache, &LayoutOptions::default());
    let page = l.pages.first().expect("a page");
    let r = render_page(&doc, page, 1.0, &RenderOptions::default());
    // The page raster is premultiplied RGBA; un-premultiply for the PNG.
    let mut rgba = Vec::with_capacity(r.pixels.len());
    for px in r.pixels.chunks_exact(4) {
        let a = px[3] as u32;
        for c in &px[..3] {
            rgba.push(((*c as u32 * 255 + a / 2) / a.max(1)).min(255) as u8);
        }
        rgba.push(px[3]);
    }
    image::save_buffer(&out, &rgba, r.width, r.height, image::ColorType::Rgba8).unwrap();
    println!("wrote {out} ({}x{})", r.width, r.height);
}
