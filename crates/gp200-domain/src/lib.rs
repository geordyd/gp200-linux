//! UI-independent, bit-preserving shared application contracts.
mod asset_metadata;
mod assignments;
mod codec;
mod dependent_models;
mod device_jobs;
mod editor;
mod evidence;
mod factory_amp_profiles;
mod firmware_backup_capture;
mod firmware_backup_review;
mod firmware_compatibility;
mod firmware_lifecycle;
mod firmware_review;
mod firmware_update;
mod globals;
mod ids;
mod intent;
mod ir_attempt;
mod merge;
mod preferences;
mod recovery;
mod services;
mod snapshot;
pub use asset_metadata::*;
pub use assignments::*;
pub use dependent_models::*;
pub use device_jobs::*;
pub use editor::*;
pub use evidence::*;
pub use factory_amp_profiles::*;
pub use firmware_backup_capture::*;
pub use firmware_backup_review::*;
pub use firmware_compatibility::*;
pub use firmware_lifecycle::*;
pub use firmware_review::*;
pub use firmware_update::*;
pub use globals::*;
pub use gp200_protocol::ExpressionSlotId;
pub use gp200_protocol::{F32Bits, RawRecord, RawTransfer};
pub use ids::*;
pub use intent::*;
pub use ir_attempt::*;
pub use merge::*;
pub use preferences::*;
pub use recovery::*;
pub use services::*;
pub use snapshot::*;

/// Lowercase hexadecimal encoding of a byte slice, such as a SHA-256 digest.
///
/// `sha2` 0.11 digests no longer implement `LowerHex`, so `format!("{:x}", ..)`
/// is replaced by this helper; the output is identical.
pub fn hex_lower(bytes: impl AsRef<[u8]>) -> String {
    use std::fmt::Write as _;
    let bytes = bytes.as_ref();
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}
