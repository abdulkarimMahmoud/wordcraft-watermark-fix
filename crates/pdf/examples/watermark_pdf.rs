//! Exports a page with a watermark to a PDF (validation only).
use wordcraft_doc::{Document, Watermark};
use wordcraft_pdf::{PdfOptions, export};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = args.get(1).cloned().unwrap_or_else(|| "مسودة".to_string());
    let out = args.get(2).cloned().unwrap_or_else(|| "/tmp/wm.pdf".to_string());
    let font = args.get(3).cloned().unwrap_or_else(|| "Aptos".to_string());
    let mut doc = Document::from_text("Hello world.\nمرحبا بالعالم");
    doc.settings.watermark =
        Some(Watermark { text, font, diagonal: true, semitransparent: false, ..Default::default() });
    let bytes = export(&doc, &PdfOptions::default()).expect("export");
    std::fs::write(&out, bytes).unwrap();
    println!("wrote {out}");
}
