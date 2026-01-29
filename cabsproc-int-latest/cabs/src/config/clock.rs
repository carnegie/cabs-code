use serde::{Serialize, Deserialize};


#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Clock {
    #[serde(rename = "generation_1")]
    Gen1 {
        signal_polarity_inverted: bool,
        two_seconds_per_pulse: bool,
        extra_hour_mark: bool,
        discriminator_cpm: usize,
        discriminator_extra_bins: usize,
        minute_mark_style: MinuteMarkStyle,
        marker_cycles_per_second: Option<usize>,
        discriminator_minutes: Option<u32>       // NEW adjust count of minutes past hour mark
    },
    #[serde(rename = "generation_2")]
    Gen2 {
        signal_polarity_inverted: bool
    }
}

impl Clock {
    pub fn marker_cycles_per_second(&self) -> usize {
        match *self {
            Self::Gen1 { marker_cycles_per_second, .. } => {
                marker_cycles_per_second.unwrap_or(5)
            },
            Self::Gen2 { .. } => {
                5
            }
        }
    }

    pub fn discriminator(&self) -> Option<(usize, usize)> {
        match *self {
            Self::Gen1 { discriminator_cpm, discriminator_extra_bins, .. } => {
                Some((discriminator_cpm, discriminator_extra_bins))
            },
            Self::Gen2 { .. } => None
        }
    }


    pub fn seconds_per_pulse(&self) -> usize {
        match *self {
            Self::Gen1 { two_seconds_per_pulse , .. } => usize::from(two_seconds_per_pulse) + 1,
            Self::Gen2 { .. } => 1
        }
    }


    /// Returns the number of minutes affected by the 'hour mark' signal.
    pub fn hour_mark_count(&self) -> u32 {
        match *self {
            Self::Gen1 { extra_hour_mark, .. } => u32::from(extra_hour_mark) + 1,
            Self::Gen2 { .. } => 1
        }
    }


    /// Return the default number of minutes affected by the 'hour dicriminator' signal,
    /// i.e. the number of the first minute which, for non-cycle-start hours, will not
    /// feature the discriminator signal.
    /// 
    /// For Gen.2 clocks this value is always 16; for Gen.1 clocks it is by default
    /// 15 but can be overridden by adding a `discriminator_mintes =` entry to
    /// the `[clock.generation_1]` section of the parameter file.
    pub fn default_discriminator_count(&self) -> u32 {
        match *self {
            Self::Gen1 { discriminator_minutes, .. } => {
                discriminator_minutes.unwrap_or(15) // minutes 0..=14
            },
            Self::Gen2 { .. } => 16  // minutes 0..=15
        }
    }

    pub fn minute_mark_style(&self) -> MinuteMarkStyle {
        match *self {
            Self::Gen1 { minute_mark_style, .. } => minute_mark_style,
            Self::Gen2 { .. } => MinuteMarkStyle::OneSecondMark // FIXME
        }
    }

    /// Returns whether the time channel has 'inverted' polarity. By default, the
    /// time decoding algorithm assumes that second and hour marks are positive
    /// pulses, i.e. are framed by a positive followed by a negative spike in the
    /// first derivative.
    pub fn signal_polarity_inverted(&self) -> bool {
        match *self {
            Self::Gen1 { signal_polarity_inverted, .. } | 
            Self::Gen2 { signal_polarity_inverted, .. } => signal_polarity_inverted
        }
    }

    pub fn has_bcd_timestamps(&self) -> bool {
        match *self {
            Self::Gen1 { .. } => false,
            Self::Gen2 { .. } => true
        }
    }

    /// Returns whether the given `hour` is the first hour within a
    /// 12 or 24-hour clock cycle.
    pub fn is_first_hour_in_cycle(&self, hour: u32) -> bool {
        hour.is_multiple_of(self.cycle_length())
    }

    /// Returns the clock's cycle length, which is either 12 or 24 hours
    /// depending on the clock generation.
    pub fn cycle_length(&self) -> u32 {
        match *self {
            Self::Gen1 { .. } => 12,
            Self::Gen2 { .. } => 24,
        }
    }
}


#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum MinuteMarkStyle {
    #[serde(rename = "one_second_mark")]
    OneSecondMark,
    #[serde(rename = "one_second_mark2")]
    OneSecondMark2,
    #[serde(rename = "one_second_mark_over_half_rate_pulses")]
    OneSecondMarkOverHalfRatePulses,
    //TwoSecMinuteMark,
}
