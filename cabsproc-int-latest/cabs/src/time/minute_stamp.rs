//! New time stamp decoding stuff for use by the minute picker
//! and subsequent new minute handling routines.
use std::fmt;
use crate::config::Clock;


/// Representation of a decoded time stamp.
#[derive(Clone, Copy, PartialEq)]
pub struct Stamp {
    inner: u32,
    discriminator_level: f32
}


pub struct Display<'a> {
    stamp: &'a Stamp,
    level_threshold: f32
}


impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let stamp =self.stamp;
        let has_discriminator = stamp.discriminator() >= self.level_threshold;
        let disc_ind = if has_discriminator { "+" } else { "-" };
        let d = stamp.discriminator_level; // FIXME
        if *stamp == Stamp::INVALID {
            write!(f, "---:--:-- ?        ")
        } else if stamp.check_set(Stamp::HOUR_MARK) && !stamp.check_set(Stamp::HAS_BCD_CODE) {
            //let has_4s_signal = if stamp.check_set(Stamp::HOUR_DISCRIMINATOR) { "+" } else { "-" };
            write!(f, "+++:++:++ {disc_ind} {d:7.4}")
        } else {
            //let has_4s_signal = if stamp.check_set(Stamp::HOUR_DISCRIMINATOR) { "+" } else { "-" };
            if stamp.check_set(Stamp::HAS_BCD_CODE) {
                let bcd = stamp.inner & 0x0fff_ffff;
                let (od, hr, mn) = (bcd >> 16, bcd >> 8 & 0xff, bcd & 0xff);
                write!(f, "{od:03x}:{hr:02x}:{mn:02x} {disc_ind} {d:7.4}")
            } else {
                write!(f, "---:--:-- {disc_ind} {d:7.4}")
            }    
        }
    }
}

/*impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let d = self.discriminator_level; // FIXME
        if *self == Self::INVALID {
            write!(f, "---:--:-- ?")
        } else if self.check_set(Self::HOUR_MARK) && !self.check_set(Self::HAS_BCD_CODE) {
            let has_4s_signal = if self.check_set(Self::HOUR_DISCRIMINATOR) { "+" } else { "-" };
            write!(f, "+++:++:++ {has_4s_signal} {d:7.4}")
        } else {
            let has_4s_signal = if self.check_set(Self::HOUR_DISCRIMINATOR) { "+" } else { "-" };
            if self.check_set(Self::HAS_BCD_CODE) {
                let bcd = self.inner & 0x0fff_ffff;
                let (od, hr, mn) = (bcd >> 16, bcd >> 8 & 0xff, bcd & 0xff);
                write!(f, "{od:03x}:{hr:02x}:{mn:02x} {has_4s_signal} {d:7.4}")
            } else {
                write!(f, "---:--:-- {has_4s_signal} {d:7.4}")
            }    
        }
    }
}*/


impl Stamp {
    // private consts for flag fields
    const STAMP_VALID: u32 = 0x8000_0000;
    const HOUR_DISCRIMINATOR: u32 = 0x4000_0000;
    const HAS_BCD_CODE: u32 = 0x2000_0000;
    const CODE_VALID: u32 = 0x1000_0000;
    // TODO HOUR MARKS messy!
    const HOUR_MARK: u32 = Self::STAMP_VALID | Self::CODE_VALID;


    pub fn display<'a>(&'a self, level_threshold: f32) -> Display<'a> {
        Display {
            stamp: self,
            level_threshold
        }
    }


    pub fn has_hour_mark(&self) -> bool {
        self.inner == Self::HOUR_MARK || self.inner == Self::HOUR_MARK | Self::HOUR_DISCRIMINATOR
    }

    /// Special value inticating an invalid time stamp.
    pub const INVALID: Self = Self {
        inner: 0,
        discriminator_level: 0.0
    };

    // internal
    fn check_set(self, flag: u32) -> bool {
        self.inner & flag == flag
    }

    pub fn discriminator(&self) -> f32 {
        self.discriminator_level
    }
    // NEW
    pub fn discriminator2(&self) -> Option<f32> {
        if self.check_set(Self::STAMP_VALID) {
            Some(self.discriminator_level)
        } else {
            None
        }
    }

    pub fn set_disciminator(self, discriminator: f32) -> Self {
        Self { discriminator_level: discriminator, .. self }
    }


    /// Returns a metric for the misfit between this time stamp and a minute to compare to.
    ///
    /// If the stamp is a valid hour mark, its minute is assumed to be zero; any other provided
    /// value will return a maximum misfit of 8. Likewise, if a valid stamp's 4-second signal
    /// flag is unset and the provided minute is less than or equal to 15, a maximum misfit
    /// of 8 is returned, as the 4-second signal should be present during the first 15 minutes
    /// of every hour.
    ///
    /// Otherwise, if the stamp includes a valid BCD code, the mismatch will be the number of bits
    /// that differ between the stamp's minute and the provided minute if both were BCD encoded.
    ///
    /// If none of the above criteria is matched, no misfit value is returned.
    ///
    /// The choice of assigning maximum misfit values for a mismatched hour mark or 4-second
    /// signal reflects the observation that detection of these two signals is far more robust
    /// than BCD time stamp decoding.
    ///
    #[must_use] pub fn test_minute(self, clock: &Clock, minute: u32) -> Option<u32> {
        let hour_mark_duration = clock.hour_mark_count();
        assert!(minute < 60); // or could modulo it here...
        let mut misfit: Option<u32> = None;
        let mut add_misfit = |value| {
            misfit = Some(misfit.unwrap_or_default() + value);
        };

        if self.check_set(Self::STAMP_VALID) {
            if minute > 0 { // minute 0 is very unreliable
                if self.check_set(Self::HOUR_DISCRIMINATOR) {
                    if minute < clock.default_discriminator_count() {
                        add_misfit(0)
                    } else {
                        add_misfit(1) // HACK
                    }
                } else if minute < clock.default_discriminator_count() {
                    add_misfit(8)
                } else {
                    add_misfit(0)
                }
            }

            // TODO absense of hour marks not checked??? (weighting...)
            if self.has_hour_mark() {
                if minute < hour_mark_duration {
                    add_misfit(0); // good
                }
            } else if minute >= hour_mark_duration {
                add_misfit(0); // good
            } // false positives and negatives not weighted ???

            if self.check_set(Self::HAS_BCD_CODE | Self::CODE_VALID) {
                let bcd_minute = (minute / 10) << 4 | (minute % 10);
                let bcd_misfit = ((self.inner & 0xff) ^ bcd_minute).count_ones();
                add_misfit(bcd_misfit);
            }
        }

        clock.discriminator();
        //println!("TEST: {minute:02} {self} -> {misfit:?}");
        misfit
    }



    // NEW NEW NEW
    #[must_use] pub fn test_hour_and_minute(self, _clock: &Clock, hour: u32, minute: u32) -> Option<u32> {
        assert!(minute < 60); // or could modulo it here...
        let mut misfit: Option<u32> = None;
        let mut add_misfit = |value| {
            misfit = Some(misfit.unwrap_or_default() + value);
        };

        if self.check_set(Self::STAMP_VALID) {
/* PHASE2 TEST -- HACK 20250730
            let should_have = minute < clock.default_discriminator_count() || hour == 0;
            if self.check_set(Self::HAS_4S_SIGNAL) == should_have {
                add_misfit(0)
            } else {
                if minute == 0 {
                    add_misfit(4) // tweak: minute 0 often has false negatives, so downweight
                } else {
                    add_misfit(8)
                }
            }
*/

            // TODO absense of hour marks not checked??? (weighting...)
            /*if self.has_hour_mark() {
                if minute < clock.hour_mark_count() {
                    add_misfit(0); // good
                }
            } else {
                if minute >= hour_mark_duration {
                    add_misfit(0); // good
                }
            }*/ // false positives and negatives not weighted ???

            if self.check_set(Self::HAS_BCD_CODE | Self::CODE_VALID) {
                let bcd = (hour / 10) << 12 | (hour % 10) << 8 | (minute / 10) << 4 | (minute % 10);
                let bcd_misfit = ((self.inner & 0xffff) ^ bcd).count_ones();
                if bcd_misfit > 0 {
                    add_misfit(7 + bcd_misfit); // always has misfit of at least 8
                } else {
                    add_misfit(0);
                }
            }
        }
        //println!("TEST: {minute:02} {self} -> {misfit:?}");
        misfit
    }

//-------

    // NEW NEW NEW (MEGANEW 2025-11)
    #[must_use] pub fn test_12hour_and_minute(self, clock: &Clock, hour: u32, minute: u32, level_threshold: f32) -> Option<u32> {
        assert!(minute < 60); // or could modulo it here...

  //      let mut count_minute_pos_match = 0;
    //    let mut count_neg_match = 0;

        let mut misfit: Option<u32> = None;
        let mut count = 0;
        let mut add_misfit = |value| {
            misfit = Some(misfit.unwrap_or_default() + value);
            count += 1;
        };

        if self.check_set(Self::STAMP_VALID) {
            let has_discriminator = self.discriminator() > level_threshold;
            let should_have = minute < clock.default_discriminator_count() || hour.is_multiple_of(12);
            if has_discriminator == should_have {
                add_misfit(0);

                // NEW:
                /*if should_have {
                    if minute < clock.default_discriminator_count() {
                        count_minute_pos_match += 1; // pluses only count during early phase of minute
                    } else {
                        count_hour_pos_match += 1;
                    }
                } else {
                    count_neg_match += 1; // negatives that match always count (for hours AND minutes)
                }*/

            } else {
                // experiment with different weights for different minutes
                match minute {
                    0 => add_misfit(4), // false negatives common on minute 0
//                    59 if has_discriminator => add_misfit(12), // weight heavier
                    _ => add_misfit(8) // standard weight
                }
            }
            if self.check_set(Self::HOUR_MARK) && minute == 0 {
                add_misfit(0); // a good one!!!
            }
        }

        // Both MUST be present: (and their total should be larger than misfits)
//        if count_minute_pos_match < 10 || count_neg_match < 10 {
//            return None;
//        }

        //println!("TEST: {minute:02} {self} -> {misfit:?}");
        misfit.map(|inner| inner / count)
    }


    /// Return a metric for the mismatch between this time stamp and an hour and quarter to compare to.
    ///
    /// If a valid stamp's 4-second signal is set and the stamp is assumed to lie within the latter 3/4
    /// of an hour and the assumed hour is other than zero, a maximum misfit value of 8 is returned.
    /// This test reflects that for most hours, minutes 16 through 59 should not have the 4-second signal
    /// present; only the zeroth hour has the 4-second signal present throughout to act as a strat-of-day
    /// marker.
    /// 
    /// Otherwise, if the stamp includes a valid BCD code, the mismatch will be the number of bits
    /// that differ between the stamp's hour and the provided hour if both were BCD encoded.
    #[must_use] pub fn test_hour(self, clock: &Clock, hour: u32, minute: u32) -> Option<u32> {
        assert!(hour < 24 && minute < 60);
        let mut misfit: Option<u32> = None;
        let mut add_misfit = |value| {
            misfit = Some(misfit.unwrap_or_default() + value);
        };

        if self.check_set(Self::STAMP_VALID) {
            // Test presence of discriminator signal
            // For hour identification this only matters beyond the default discriminator count
            if minute >= clock.default_discriminator_count()
                && self.check_set(Self::HOUR_DISCRIMINATOR) {
                    if clock.is_first_hour_in_cycle(hour) {
                        add_misfit(0);
                    } else {
                        add_misfit(8);
                    }
                }

            // TEST FOR GEN2 clocks only:
            // TODO perform following test only for gen2 clocks
            // If a seemingly valid BCD time stamp was found, calculate misfit as
            // number of bits that differ between predicted and decoded time stamp.
            if self.check_set(Self::HAS_BCD_CODE | Self::CODE_VALID) {
                let bcd_hour = (hour / 10) << 4 | (hour % 10);
                let bcd_misfit = ((self.inner >> 8 & 0xff) ^ bcd_hour).count_ones();
                misfit = Some(misfit.unwrap_or_default() + bcd_misfit);
            }
        }

        misfit
    }

    /// Return a metric for the mismatch between this time stamp and a day number to compare to.
    ///
    /// Unless the stamp includes a valid BCD code, no day number information can be extracted.
    /// If the stamp does includes a valid BCD code, the mismatch will be the number of bits
    /// that differ between the stamp's day and the provided day if both were BCD encoded.
    ///
    /// Note that as a quirk of the recording system, the last day of a year is encoded as day
    /// zero of the following year. To take care of this, it is necessary to provide information
    /// on whether the recording was started within a leap year. (Each recording covers typically
    /// up to about three months; no recording spans more than a single year-boundary.)
    #[must_use] pub fn test_day(self, stamp_day: u32) -> Option<u32> {
        assert!(stamp_day < 366); // stamp days run from 0..=365
        if self.check_set(Self::HAS_BCD_CODE | Self::CODE_VALID) {
            let bcd_day = (stamp_day / 100) << 8 | (stamp_day / 10 % 10) << 4 | (stamp_day % 10);
            let self_day = self.inner >> 16 & 0xfff;

            // this consistency check does seem to help a little bit
            // could perhaps do something like this for hours etc too...
            let test = (self_day & 0xf) + (self_day >> 4 & 0xf) * 10 + (self_day >> 8 & 0xf) * 100;
            //println!("BLAH: >> {self_day:03x} {test:03}");
            if test < 366 {
                return Some((self_day ^ bcd_day).count_ones());
            }
        }
        None
    }


    /// Non-BCD decoder
    #[must_use] pub fn from_harmonic_signal(has_4s_signal: bool) -> Stamp {
    //#[must_use] pub fn from_harmonic_signal(discriminator: f32) -> Stamp {
        Stamp {
            inner: Self::STAMP_VALID | (u32::from(has_4s_signal) * Self::HOUR_DISCRIMINATOR),
            discriminator_level: 0.0
        }
    }


    /// Non-BCD decoder
    #[must_use] pub fn from_markers(is_hour_mark: bool, has_marker_signal: bool) -> Stamp {
    //#[must_use] pub fn from_markers(is_hour_mark: bool, discriminator: f32) -> Stamp {
        Stamp {
            inner: Self::STAMP_VALID
            | (u32::from(is_hour_mark) * Self::CODE_VALID)
            | (u32::from(has_marker_signal) * Self::HOUR_DISCRIMINATOR),
            discriminator_level: 0.0
        }
    }
    

    /// BCD decoder
    #[must_use] pub fn decode_bcd(self, pulses: &[f64], max_zero: f64, min_one: f64) -> Stamp {

        // Decode a single bit by comparing to two threshold values
        fn decode_bit(pulse: f64, max_zero: f64, min_one: f64) -> Option<u32> {
            if pulse < max_zero {
                Some(0)
            } else if pulse > min_one {
                Some(1)
            } else {
                None
            }
        }

        // Decode a single BCD digit, doing consistency checking
        fn decode_digit(pulses: &[f64], max_zero: f64, min_one: f64) -> Option<u32> {
            let mut digit = 0;
            for &pulse in pulses.iter().take(4) {
                if let Some(bit) = decode_bit(pulse, max_zero, min_one) {
                    digit >>= 1;
                    digit |= bit << 3;
                } else {
                    return None;
                }
            }
            Some(digit)
        }

        // TODO this may be made more flexible?
        assert!(pulses.len() > 59);

        // Setup variables to collect parts:
        let mut inner = self.inner;
        let mut has_bcd_code = Self::HAS_BCD_CODE;
        let mut code_valid = Self::CODE_VALID;
        let mut bits = 0;

        // Decode seven BCD digits:
        for i in 0..7 {
            if let Some(digit) = decode_digit(&pulses[1 + i * 5..], max_zero, min_one) {
                if digit > 9 {
                    code_valid = 0;
                    // so far unimplemented
                }
                bits >>= 4;
                bits |= digit << 24;
            } else {
                has_bcd_code = 0;
            }
        }

        // Optional: Check that all unused pulses look like zero bits
        for &pulse in &pulses[37..59] {
            if decode_bit(pulse, max_zero, min_one).unwrap_or(1) == 1 {
                has_bcd_code = 0;
            }
        }

        // Only if HAS_BCD_CODE is set, do CODE_VALID and bits make sense:
        if has_bcd_code != 0 && bits != 0 { // NEW throw out cases that decode to 000:00:00
            inner |= has_bcd_code | code_valid | bits;
        }

        Stamp {
            inner, .. self
        }
    }
}
