use serde::Deserialize;

/// Tape epoch.
///
/// The date information contained in Carnegie analog seismograph
/// recording timestamps is limited to the day of the year. The year
/// number must be collected from external sources, such as a reel
/// label, and hand entered into a configuration file. In a sense,
/// this makes every tape timestamped in relation to a tape specific
/// epoch.
///
/// Timestamp day numbers typically (but not always) roll over at the
/// end of the year. As tapes span year boundaries, this may lead to
/// ambiguity as to whether a given day number belongs to the end of
/// the tape's start year, or to the beginning of its second year. Luckily,
/// due to tape capacity limitations, start and end dates of any tape
/// recording are typically less than 4 months apart; no tape is
/// expected to have gotten even close to covering an entire year.
/// This means that by specifiying a "pivot day" just before the start
/// of a recording one can easily disambiguate days falling into one
/// year or the other.
#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "EpochUnchecked")]
pub struct Epoch {
    /// The year in which the recording was started.
    pub start_year: u16,
    /// A day of the year equal to or precending the start of the
    /// recording. Any day number from the recording's time track
    /// that precedes this pivot day is assumed to belong to the year
    /// following the recording's start year.
    pub start_day: u16,
    /// Fixed offset to apply when transforming to 'true' time 
    pub time_zone_offset: i16,

    is_leap_year: bool
}

// Temporary struct for parsing, prior to validation
#[derive(Deserialize)]
struct EpochUnchecked {
    start_year: u16,
    start_month: u16,
    time_zone_offset: Option<i16>
}

impl std::convert::TryFrom<EpochUnchecked> for Epoch {
    type Error = &'static str;

    fn try_from(value: EpochUnchecked) -> Result<Self, Self::Error> {
        let offset = value.time_zone_offset.unwrap_or_default();
        Self::try_new(value.start_year, value.start_month, offset)
    }
}


impl Epoch {
    /// Returns number of days in the start year of the recording.
    #[must_use] pub fn days_in_start_year(&self) -> u32 {
        365 + u32::from(self.is_leap_year)
    }

    /// Returns whether the start year is a leap year.
    #[must_use] pub fn is_leap_year(&self) -> bool {
        let y = self.start_year;
        (y % 4 == 0) && ((y % 100 != 0) || (y % 400 == 0))
    }

    /// Setup an Epoch by providing the year and month corresponding to the start
    /// of a tape recording. (The month could be alternatively any month preceding
    /// the start of the recording, as long as it does not overlap with the end of
    /// the recording for tapes that span a year-boundary; the month number is
    /// only used for solving potential day-number ambiguities in multi-year
    /// recordings.)
    pub fn try_new(start_year: u16, start_month: u16, offset: i16) -> Result<Epoch, &'static str> {
        fn is_leap_year(yr: u16) -> bool {
            (yr % 4 == 0) && ((yr % 100 != 0) || (yr % 400 == 0))
        }

        fn first_day_of_month(is_leap_year: bool, month: u16) -> Result<u16, &'static str> {
            const FIRST_DAY_NON_LEAP_YEAR: [u16; 12] = [
                1, 32, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335
            ];
            if !(1..=12).contains(&month) {
                return Err("month outside of range [1, 12]")
            }
            Ok(FIRST_DAY_NON_LEAP_YEAR[month as usize - 1] +
                u16::from(is_leap_year && month >= 2))
        }

        let is_leap_year = is_leap_year(start_year);
        let start_day = first_day_of_month(is_leap_year, start_month)?;

        Ok(Self {
            start_year,
            start_day,
            time_zone_offset: offset,
            is_leap_year
        })
    }


/* FIXME MOVE ELSEWHERE    /// Function to be used for testing only: push any late 1960s start years into the 2000s.
    ///
    /// Rationale: As discovered the hard way, some seismic software, such as `pql` has trouble
    /// handling data predating January 1 1970 (i.e. UNIX time 0). Regardless, use of such
    /// software proved helpful during troubleshooting issues with early tapes, so to use it,
    /// it proved occasionally helpful to temporarily override the tape's start date with a
    /// later bogus value. Early on, this was done by editing the tape's parameter file, but that
    /// introduced the risk that such a 'hack' may be left in after testing. So a feature was
    /// added to cabsproc to enable a year-shift via a command line setting.

    pub fn override_start_yearhack_start_year_for_testing(&mut self) {
        if self.start_year >= 1965 && epoch.start_year < 1970 {
            self.start_year += 40;
        }
    }

    // For testing: move start years within the late 1960s into the late 2000s

    //
    if true && epoch.start_year >= 1965 && epoch.start_year < 1970 {
        epoch.start_year += 20;
    }
*/


}
