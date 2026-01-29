
use std::path::PathBuf;
use std::borrow::Cow;


// -------------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gain {
    Low,
    Mid,
    High,
    Time,
}

impl Gain {
    pub fn attenuation(self) -> i32 {
        match self {
            Gain::Low => 400,
            Gain::Mid => 20,
            Gain::High | Gain::Time => 1,
        }
    }
}


// -----------

/// Tape read head selection
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Head {
    /// Narrow gap head
    NG,
    /// Wide gap head
    WG,
    /// Hall head
    HH,
}


impl Head {
    /// Provide a two-letter code to represent the head.
    /// Useful for documenting the head through a SEED location code.
    pub fn code(self) -> &'static str {
        use self::Head::{HH, NG, WG};
        match self {
            NG => "NI", //"NG", // "NN" narrow-gap non-integrated
            WG => "WG",
            HH => "HH",
        }
    }
}

// ===============================================================================

/// Tape track
///
/// Each DTM broad band tape has 16 tracks. The purpose and ordering of the tracks are identical
/// for all tapes, so track numbers unambiguously identify track purpose. However, referring to
/// tracks only by number is inconvenient and error prone, so each track has a standardized mnemonic
/// assigned to it. This enum maps (slightly modified) mnemonics to track numbers.
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(clippy::upper_case_acronyms)]
pub enum Track {
    LPLV = 1,
    SPMV = 2,
    LPMV = 3,
    SPHV = 4,
    LPHV = 5,
    TIME = 6,
    LPHN = 7,
    SPHN = 8,
    LPMN = 9,
    SPMN = 10,
    LPLN = 11,
    LPLE = 12,
    LPME = 13,
    SPME = 14,
    LPHE = 15,
    SPHE = 16,
}


impl Track {
    pub fn name(self) -> &'static str {
        use self::Track::{LPHE, LPHN, LPHV, LPLE, LPLN, LPLV, LPME, LPMN, LPMV, SPHE, SPHN, SPHV, SPME, SPMN, SPMV, TIME};
        match self {
            LPLV => "LPLV",
            SPMV => "SPMV",
            LPMV => "LPMV",
            SPHV => "SPHV",
            LPHV => "LPHV",
            TIME => "TIME",
            LPHN => "LPHNS",
            SPHN => "SPHNS",
            LPMN => "LPMNS",
            SPMN => "SPMNS",
            LPLN => "LPLNS",
            LPLE => "LPLEW",
            LPME => "LPMEW",
            SPME => "SPMEW",
            LPHE => "LPHEW",
            SPHE => "SPHEW",
        }
    }

    pub fn short(self) -> &'static str {
        use self::Track::{LPHE, LPHN, LPHV, LPLE, LPLN, LPLV, LPME, LPMN, LPMV, SPHE, SPHN, SPHV, SPME, SPMN, SPMV, TIME};
        match self {
            LPLV => "HLZ", //"LLV",
            SPMV => "EMZ", //"SMV",
            LPMV => "HMZ", //"LMV",
            SPHV => "EHZ", //"SHV",
            LPHV => "HHZ", //"LHV",
            TIME => "TIM",
            LPHN => "HHN", //"LHN",
            SPHN => "EHN", //"SHN",
            LPMN => "HMN", //"LMN",
            SPMN => "EMN", //"SMN",
            LPLN => "HLN", //"LLN",
            LPLE => "HLE", //"LLE",
            LPME => "HME", //"LME",
            SPME => "EME", //"SME",
            LPHE => "HHE", //"LHE",
            SPHE => "EHE", //"SHE",
        }
    }


    pub fn gain(self) -> Gain {
        use self::Track::{LPHE, LPHN, LPHV, LPLE, LPLN, LPLV, LPME, LPMN, LPMV, SPHE, SPHN, SPHV, SPME, SPMN, SPMV, TIME};
        match self {
            LPLV | LPLN | LPLE => Gain::Low,
            LPMV | LPMN | LPME | SPMV | SPMN | SPME => Gain::Mid,
            LPHV | LPHN | LPHE | SPHV | SPHN | SPHE => Gain::High,
            TIME => Gain::Time,
        }
    }
}



// -------------

/// Meta-data about a digitizer channel.
pub struct Channel {
    /// The number of the digitizer channel.
    no: usize,
    /// The input signal's source to the digitizer channel,
    /// provided one was connected to it.
    input: Option<(Track, Head)>,
}


impl Channel {
    pub fn output(&self) -> Cow<'_, str> {
        if let Some(input) = self.input {
            Cow::Borrowed(input.0.short())
        } else {
            Cow::Owned(format!("{:03}", self.no))
        }
    }

    pub fn loc(&self) -> Cow<'_, str> {
        if let Some(input) = self.input {
            Cow::Borrowed(input.1.code())
        } else {
            Cow::Borrowed("")
        }
    }

    // TODO perhaps enable with/without .gz paths? and rename to input_path?
    pub fn input_path(&self, base: &str) -> PathBuf {
        let mut buf = PathBuf::from(base);
        // NEW input file naming convention as in: channel-01.u16.gz
        buf.push(format!("channel-{:02}.u16.gz", self.no));
        // OLD input file naming conevntion as in: 01.bin
        //buf.push(format!("{:02}.bin", self.no));
        buf
    }
}





// -------------

/// The channel layout for a specific digitization setup.
/// Essentially this is a table of all activated digitizer channels,
/// listing which input signal (track and head) was fed into which
/// digitizer channel.
pub struct Layout<'a> {
    channels: &'a [Option<(Track, Head)>],
    time: usize,
}


impl<'a> Layout<'a> {
    /// Lookup a precompiled layout by name.
    pub fn lookup(name: &str) -> Option<Layout<'_>> {
        _lookup(name)
    }


    /// Create a new layout from an array of digitizer channel
    /// specifications.
    ///
    /// # panics
    /// There must be _exactly one_ TIME channel among the digitizer channels.
    pub fn new(channels: &'a [Option<(Track, Head)>]) -> Layout<'a> {
        // Find the time channel
        let mut time: Option<usize> = None;
        for (i, channel) in channels.iter().enumerate() {
            if let Some(channel) = channel
                && channel.0 == Track::TIME {
                    assert!(time.is_none(), "time channel not unique");
                    time = Some(i);
                }
        }
        let time = time.expect("no time channel specified");

        Layout {
            channels,
            time,
        }
    }


    pub fn is_time(&self, i: usize) -> bool {
        println!("IS_TIME: {} {}", i, self.time);
        i == self.time
    }


    /// Pretty-print a description of this layout.
    pub fn report(&self) {
        println!("    channel track   head");
        for (i, channel) in self.channels.iter().enumerate() {
            if let Some(channel) = channel.as_ref() {
                println!("    {:<5}{} {:7} {:?}",
                         i + 1,
                         if channel.0 == Track::TIME { "->" } else { "  " },
                         channel.0.name(),
                         channel.1);
            } else {
                println!("    {:<7} --", i + 1);
            }
        }
    }


    /// Returns a numbered channel from this layout.
    pub fn channel(&self, n: usize) -> Channel {
        let input = if n > 0 && n <= self.channels.len() {
            self.channels[n - 1]
        } else {
            None
        };
        Channel { no: n, input }
    }


    /// Returns the time channel from this layout.
    pub fn time(&self) -> Channel {
        Channel {
            no: self.time + 1,
            input: self.channels[self.time],
        }
    }

    #[allow(clippy::len_without_is_empty)]
    /// Returns the number of channels in this layout.
    pub fn len(&self) -> usize {
        self.channels.len()
    }
}


// Private function to lookup a precompiled channel layout by name.
fn _lookup(name: &str) -> Option<Layout<'_>> {
    use self::Track::{LPHE, LPHN, LPHV, LPLE, LPLN, LPLV, LPME, LPMN, LPMV, SPHE, SPHN, SPHV, SPME, SPMN, SPMV, TIME};
    use self::Head::{NG, WG};

    // Channel config for first Cusco tape digitization experiment.
    static CUS_EXP1: [Option<(Track, Head)>; 13] = [
        Some((TIME, NG)),
        Some((LPMV, NG)),
        Some((SPMV, NG)),
        Some((LPHN, NG)),
        Some((SPMN, NG)),
        Some((LPHE, NG)),
        Some((SPME, NG)),
        None,
        Some((LPHV, NG)),
        Some((SPHV, NG)),
        Some((LPMN, NG)),
        Some((SPHN, NG)),
        Some((LPME, NG)),
        // 14: SPHE - not recorded
    ];

    // Channel config for second Cusco tape digitization experiment (2017-01-26).
    static STANDARD_NG: [Option<(Track, Head)>; 16] = [
        Some((LPLV, NG)),
        Some((SPMV, NG)),
        Some((LPMV, NG)),
        Some((SPHV, NG)),
        Some((LPHV, NG)),
        Some((TIME, NG)),
        Some((LPHN, NG)),
        Some((SPHN, NG)),
        Some((LPMN, NG)),
        Some((SPMN, NG)),
        Some((LPLN, NG)),
        Some((LPLE, NG)),
        Some((LPME, NG)),
        Some((SPME, NG)),
        Some((LPHE, NG)),
        Some((SPHE, NG))
    ];


    static STANDARD_WG: [Option<(Track, Head)>; 16] = [
        Some((LPLV, WG)),
        Some((SPMV, WG)),
        Some((LPMV, WG)),
        Some((SPHV, WG)),
        Some((LPHV, WG)),
        Some((TIME, WG)),
        Some((LPHN, WG)),
        Some((SPHN, WG)),
        Some((LPMN, WG)),
        Some((SPMN, WG)),
        Some((LPLN, WG)),
        Some((LPLE, WG)),
        Some((LPME, WG)),
        Some((SPME, WG)),
        Some((LPHE, WG)),
        Some((SPHE, WG))
    ];

    static TEST0418_8CH_NG: [Option<(Track, Head)>; 8] = [
        Some((LPLV, NG)),
        Some((SPMV, NG)),
        Some((LPMV, NG)),
        Some((SPHV, NG)),
        Some((LPHV, NG)),
        Some((TIME, NG)),
        Some((LPHN, NG)),
        Some((SPHN, NG))
    ];

    static TEST0418_8CH_WG: [Option<(Track, Head)>; 8] = [
        Some((LPLV, WG)),
        Some((SPMV, WG)),
        Some((LPMV, WG)),
        Some((SPHV, WG)),
        Some((LPHV, WG)),
        Some((TIME, WG)),
        Some((LPHN, WG)),
        Some((SPHN, WG))
    ];


    match name {
        "cus_exp1" => Some(Layout::new(&CUS_EXP1)),
        "test0418_8ch_ng" => Some(Layout::new(&TEST0418_8CH_NG)),
        "test0418_8ch_wg" => Some(Layout::new(&TEST0418_8CH_WG)),
        "standard_ng" | "Standard_NG_16_Channels" => Some(Layout::new(&STANDARD_NG)),
        "standard_wg" => Some(Layout::new(&STANDARD_WG)),
        _ => None,
    }
}


#[cfg(test)]
mod tests {
    #[test]
    fn channel_layout() {
        use super::Layout;
        let layout = Layout::lookup("standard_ng").unwrap();
        layout.report();
        println!("time channel: {}", layout.time().no);
    }
}
