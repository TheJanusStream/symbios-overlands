//! What the game does with water; how it looks is the record's, and its
//! fallbacks are [`crate::basis::water`].

// --- Avatar-wake perturbation simulation -------------------------
// Behaviour constants for the CPU perturbation pool
// (`crate::interaction::perturbation`). These are engine-tuning
// values, not authored per-volume - the per-volume amplitude /
// wavelength / decay knobs live on `pds::WaterSurface`. Lifetimes
// are seconds; rates are spawns-per-second.
pub mod wake;
