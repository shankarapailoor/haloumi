//! Stand-in for the LLZK output module when the `llzk-backend` feature is
//! off: no MLIR is linked, and requesting LLZK output is an error.

/// Never constructed: LLZK fields are not supported without the backend.
#[derive(Debug, thiserror::Error)]
pub enum FieldError {
    /// LLZK output was requested from a Picus-only build.
    #[error("this extractor was built without the llzk-backend feature")]
    Unavailable,
}

/// LLZK output configuration (unused without the backend).
#[allow(dead_code)]
pub struct LlzkConfig {
    opt: bool,
}

impl LlzkConfig {
    pub fn new(opt: bool) -> Self {
        Self { opt }
    }
}
