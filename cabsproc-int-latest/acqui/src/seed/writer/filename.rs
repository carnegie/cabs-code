//! Output file naming configuration.

use crate::util::time::Time;
use super::super::stream::ChannelSpec;
use std::borrow::Cow;

use crate::fdsn::HasChannelKey;


/// A naming configuration for writing data files.
pub trait NamingConfig {
    /// Return name of directory to place data file in.
    fn dir_name(&self, spec: &ChannelSpec, time: &Time) -> String;

    /// Return name of data file (without directory name).
    fn file_name(&self, spec: &ChannelSpec, time: &Time) -> String;
}


/// Naming configuration according to AcquiTools defaults for MiniSEED output files.
pub struct AcquiMseedNaming<'a> {
    base: Cow<'a, str>,
}


impl<'a> AcquiMseedNaming<'a> {
    /// Create new naming configuration from base directory name.
    pub fn new<S>(base: S) -> AcquiMseedNaming<'a> where S: Into<Cow<'a, str>> {
        AcquiMseedNaming { base: base.into() }
    }
}


impl NamingConfig for AcquiMseedNaming<'_> {
    fn dir_name(&self, s: &ChannelSpec, t: &Time) -> String {
        let net = &s.station.network.id.net;
        let stn = &s.station.id.stn;
        let (yr, od) = t.yo();
        format!("{}/{}.{}.{:04}.{:03}", self.base, net, stn, yr, od)
    }

    fn file_name(&self, s: &ChannelSpec, t: &Time) -> String {
        let loc = &s.id.loc_code();
        let chn = &s.id.chn_code();
        let (hr, mn, sc) = t.hms();
        let ms = t.ms();
        format!("{chn}.{loc}.{hr:02}.{mn:02}.{sc:02}.{ms:03}.m")
    }
}

// ---------------------

/// Naming configuration according to AcquiTools defaults for MiniSEED output files.
pub struct CabsNamingConvention<'a> {
    base: Cow<'a, str>,
}


impl<'a> CabsNamingConvention<'a> {
    /// Create new naming configuration from base directory name.
    pub fn new<S>(base: S) -> Self where S: Into<Cow<'a, str>> {
        Self { base: base.into() }
    }
}


impl NamingConfig for CabsNamingConvention<'_> {
    fn dir_name(&self, _s: &ChannelSpec, t: &Time) -> String {
        let (yr, od) = t.yo();
        format!("{}/{yr:04}.{od:03}", self.base)
    }

    fn file_name(&self, s: &ChannelSpec, t: &Time) -> String {
        let stn = &s.station.id.stn;
        let chn = &s.id.chn_code();
        let (yr, od) = t.yo();
        let (hr, mn, sc) = t.hms();
        let ms = t.ms();
        if sc != 0 || ms != 0 {
            println!("WARNING: file starts on off-minute time: {sc:02}.{ms:03}");
        }
        format!("{stn}.{chn}.{yr:04}.{od:03}.{hr:02}.{mn:02}.mseed")
    }
}

