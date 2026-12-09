//! Type 14 contract seam. Geometry implementation is intentionally deferred to P04.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deck {
    pub x_m: f64,
    pub y_m: f64,
    pub width_m: f64,
    pub depth_m: f64,
    pub height_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub x_m: f64,
    pub y_m: f64,
    pub width_m: f64,
    pub depth_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    pub footprint_m2: f64,
    pub overlap_m2: f64,
    pub threshold_m: f64,
    pub ground_m: f64,
    pub conflict: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditError {
    NotImplemented,
    InvalidInput,
}

/// Contract for a transactional edit; it currently refuses every input without mutation.
pub fn apply_deck(
    _active: &mut Deck,
    _candidate: Deck,
    _band: Band,
) -> Result<Measurement, EditError> {
    Err(EditError::NotImplemented)
}
