//! Digitization meta-data

mod layout;
mod tape;

mod clock;


pub use tape::Tape;
pub use tape::Hint;
pub use tape::Tear;
pub use layout::Layout;
pub use layout::Channel;
pub use tape::Metadata;
pub use clock::{Clock, MinuteMarkStyle};



/// Digitization run description.
///
/// This links a tape description to parameters used during a digitization run.
pub struct Run<'a> {
    /// Tape specific metadata
    pub tape: &'a Tape,
    /// Base filename of digitizer output (TODO...)
    pub base_path: String,
    /// List of channel associations
    pub layout: Layout<'a>,
    /// List of time decoding hints
    pub hint: Vec<Hint>,
    /// List of known tear locations
    pub tears: Vec<Tear>,
}


impl<'a> Run<'a> {
    pub fn new<S>(tape: &'a Tape, base_path: S, layout: Layout<'a>, hint: &Option<Vec<Hint>>, tears: &Option<Vec<Tear>>) -> Run<'a>
        where S: Into<String>
    {
        // FIXME: UGLY!!!
        let hint = hint.clone().unwrap_or_default();
        let tears = tears.clone().unwrap_or_default();

        Run {
            tape,
            base_path: base_path.into(),
            layout,
            hint,
            tears
        }
    }
}


// -----------------------------------------------------------------------------

/*
FOLLOWING ARE TAPE DESCRIPTIONS USED IN EARLY EXPERIMENT TO GET THIS CODE WORKING.
Kept here for now for documentation... but actually obsolete.

static CUS_38_1974_0210_0423: Tape<'static> = Tape {
    stn: Borrowed("CUS"),
    year: 1974
};

//------

static CUS075: Tape<'static> = Tape {
    stn: Borrowed("CUS"),
    year: 1983
};

pub static TEST_CUS075_A: Run<'static> = Run {
    tape: Borrowed(&CUS075),
    base_path: Borrowed(".."),
    channels: Borrowed(&CHANNELS2),
};

// ----------------------------
static SWU_011: Tape<'static> = Tape {
    stn: Borrowed("SWU"),
    year: 1987
};

pub static TEST05_SWU_011_NG_1: Run<'static> = Run {
    tape: Borrowed(&SWU_011),
    base_path: Borrowed("/Data/ShieldedRoom/Test05/SWU-011-NG-1"),
    channels: Borrowed(&CHANNELS2),
};
// ---

static KMU_122: Tape<'static> = Tape {
    stn: Borrowed("KMU"),
    year: 1994
};

pub static TEST05_KMU_122_NG_1: Run<'static> = Run {
    tape: Borrowed(&KMU_122),
    base_path: Borrowed("/Data/ShieldedRoom/Test05/KMU-122-NG-1"),
    channels: Borrowed(&CHANNELS2),
};

static KMU_084: Tape<'static> = Tape {
    stn: Borrowed("KMU"),
    year: 1986
};

pub static TEST05_KMU_084_NG_1: Run<'static> = Run {
    tape: Borrowed(&KMU_084),
    base_path: Borrowed("/Data/ShieldedRoom/Test05/KMU-084-NG-1"),
    channels: Borrowed(&CHANNELS2),
};

static KMU_079: Tape<'static> = Tape {
    stn: Borrowed("KMU"),
    year: 1984
};

pub static TEST05_KMU_079_NG_1: Run<'static> = Run {
    tape: Borrowed(&KMU_079),
    base_path: Borrowed("/Data/ShieldedRoom/Test05/KMU-079-NG-1"),
    channels: Borrowed(&CHANNELS2),
};

static KMU_075: Tape<'static> = Tape {
    stn: Borrowed("KMU"),
    year: 1983
};

pub static TEST05_KMU_075_NG_1: Run<'static> = Run {
    tape: Borrowed(&KMU_075),
    base_path: Borrowed("/Data/ShieldedRoom/Test05/KMU-075-NG-1"),
    channels: Borrowed(&CHANNELS2),
};

// ----------------------------

pub static TEST0427_NG: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/Test0427/ng"),
    channels: Borrowed(&CHANNELS2),
};
*/


/*
pub static TEST0418_RUN1C: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/Test0420/wg_connected_only_motor_power"),
//  base_path: Borrowed("/Data/ShieldedRoom/Test0418/Run1c_door_closed_wg"),
    channels: Borrowed(&TEST0418_8CH_WG),
};
pub static TEST0418_RUN1B: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/Test0418/Run1b_door_closed"),
    channels: Borrowed(&TEST0418_8CH),
};
pub static TEST0418_8CHANNEL: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/Test0418/8Channels"),
    channels: Borrowed(&TEST0418_8CH),
};

pub static TIMEDIRECT: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/20170412/Time-direct-vs-filter"),
    channels: Borrowed(&CHANNELS2),
};
pub static WITHOUTCARD: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/20170412/WithoutCard"),
    channels: Borrowed(&CHANNELS2),
};
pub static ALIASNG: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/20170412/AliasNG"),
    channels: Borrowed(&CHANNELS2),
};
pub static REFNG: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/20170406/RefNG"),
    channels: Borrowed(&CHANNELS2),
};
pub static REFWG: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/20170406/RefWG"),
    channels: Borrowed(&CHANNELS2WG),
};


pub static CUS38NG: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/CUS38NG"),
    channels: Borrowed(&CHANNELS2),
};

pub static CUS38WGFULLREEL: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    base_path: Borrowed("/Data/ShieldedRoom/CUS38WGfullreel"),
    channels: Borrowed(&CHANNELS2WG),
};


pub static CUS_38_1974_0210_0423_R1: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    //base_path: Borrowed("/Data/ShieldedRoom/CUS-38-1974-0210-0423"),
    base_path: Borrowed("/Data/ShieldedRoom/MEGA"),
    channels: Borrowed(&CHANNELS),
};


pub static CRAZY_TIME_TEST: Run<'static> = Run {
    tape: Borrowed(&CUS_38_1974_0210_0423),
    //base_path: Borrowed("/Data/ShieldedRoom/CUS-38-1974-0210-0423"),
    base_path: Borrowed("CRAZY_TIME_TEST"),
    channels: Borrowed(&CHANNELS),
};
*/
