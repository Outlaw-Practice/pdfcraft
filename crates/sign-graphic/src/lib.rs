//! Visual signature graphics (drawn, typed or image), taken from `pdfcraft-sign`'s `graphic.rs`.
//! The glue below replaces the parts of `pdfcraft-sign` that file used: `SignError` (only its
//! `Pdf` variant) and the number formatter `pdf::fmt`. See `FORK.md`.

mod graphic;

pub use graphic::Graphic;

#[derive(Debug, thiserror::Error)]
pub enum SignError {
    #[error("{0}")]
    Pdf(String),
}

mod pdf {
    // Verbatim from pdfcraft-sign `src/pdf/signing.rs`.
    pub(crate) fn fmt(v: f64) -> String {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
