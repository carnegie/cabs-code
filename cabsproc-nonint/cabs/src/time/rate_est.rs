use std::fmt;

/// Rate estimate, stored internally as samples per minute
#[derive(Clone, Copy)]
pub struct RateEst {
    inner: u32
}

impl fmt::Debug for RateEst {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let rate = (self.inner + 3) / 6; // convert inner to deciHertz with rounding
        write!(f, "{:3}.{:1}", rate / 10, rate % 10)
    }
}

impl RateEst {
    // Return samples per minute.
    pub fn spm<T: From<u32>>(&self) -> T {
        self.inner.into()
    }

    // Return samples per second.
    pub fn sps<T: From<u32>>(&self) -> T {
        ((self.inner + 30) / 60).into() // TODO ceil instead of round?
    }

    // FIXME temporary
    pub fn from_sps(sps: usize) -> Self {
        let inner = u32::try_from(sps).unwrap();
        assert!(inner > 0);
        Self {
            inner: inner * 60
        }
    }


    pub fn from_spm(spm: usize) -> Self {
        let inner = u32::try_from(spm).unwrap();
        assert!(inner > 59);
        Self {
            inner
        }
    }
}

// Construct from samples per minute.
/*impl<T: TryInto<u32>> From<T> for RateEst {
    fn from(other: T) -> Self {
        let spm = other.try_into().unwrap();
        // TODO may add assertion that rate cannot be zero!!!
        // In fact, it MUST be large enough that sps cannot be zero
        Self { inner: other.into() }
    }
}*/
