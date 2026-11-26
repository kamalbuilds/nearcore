mod fetch;
mod serve;

pub(crate) use fetch::FALLBACK_TRACKING_DELAY;
pub(in crate::spice::data_manager) use fetch::{
    certified_by, fallback_items, is_done, is_pushed_to, last_certified_as_of_final_head,
    lowest_needed_height, made_pullable_by, needed_items,
};
use near_primitives::stateless_validation::state_witness::MAX_UNCOMPRESSED_STATE_WITNESS_SIZE;
pub(super) use serve::WitnessServePolicy;

/// The largest encoded witness: the witness size limit plus the `SpiceData` variant tag.
pub(in crate::spice::data_manager) const MAX_ENCODED_LENGTH: u64 =
    MAX_UNCOMPRESSED_STATE_WITNESS_SIZE + 1;
