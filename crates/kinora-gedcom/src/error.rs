use thiserror::Error;

#[derive(Debug, Error)]
pub enum GedcomError {
    #[error("GEDCOM error on line {line}: {message}")]
    Parse { line: usize, message: String },
    #[error("not a GEDCOM file")]
    NotGedcom,
    #[error("GEDCOM structure is missing a required record: {0}")]
    Missing(&'static str),
}
