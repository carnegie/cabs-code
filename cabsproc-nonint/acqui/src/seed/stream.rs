//! SEED stream description.

use std::rc::Rc;
use super::meta2::StationDef;
use crate::util::rate::Rate;
use super::meta::Format;

use crate::fdsn::ChannelKey;


// =============================================================================================

/// Parameters shared by all SEED streams.
#[derive(PartialEq, Eq)]
pub struct ChannelSpec {
    pub id: ChannelKey,
    pub station: Rc<StationDef>,
    pub rec_len: usize,
}

// =============================================================================================

/// ChannelSpec of state-of-health log data.
#[derive(PartialEq, Eq)]
pub struct LogStreamDef {
    pub stream: ChannelSpec,
}
// ==============================================

/// ChannelSpec of time series data.
///
/// The `DataChannelSpec` struct extends a generic `ChannelSpec` with a sampling `Rate` and a `Format`,
/// both essential time series parameters.
#[derive(PartialEq, Eq)]
pub struct DataChannelSpec {
    pub stream: ChannelSpec,
    pub rate: Rate,
    pub format: Format,
}
