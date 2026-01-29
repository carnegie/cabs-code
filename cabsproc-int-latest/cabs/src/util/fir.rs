// ------------
// TODO move following to separate file?
pub struct FirFilter {
    offset: usize,
    coef: &'static [i32],
    norm: i32
}


// First order derivative filters seem very good for peak location detection:
#[allow(dead_code)]
pub const SAVITZKY_GOLAY_N7_D1: FirFilter = FirFilter {
    offset: 5,
    coef: &[-3, -2, -1, 0, 1, 2, 3],
    norm: 110
};




// First order derivative filters seem very good for peak location detection:
#[allow(dead_code)]
pub const SAVITZKY_GOLAY_N11_D1: FirFilter = FirFilter {
    offset: 5,
    coef: &[-5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5],
    norm: 110
};

// 15 points wide filter seems to be a good compromise for sampling rates expected
#[allow(dead_code)]
pub const SAVITZKY_GOLAY_N15_D1: FirFilter = FirFilter {
    offset: 7,
    coef: &[-7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7],
    norm: 280
};

// 25 points wide filter (massive)
#[allow(dead_code)]
pub const SAVITZKY_GOLAY_N25_D1: FirFilter = FirFilter {
    offset: 15,
    coef: &[-12, -11, -10, -9, -8, -7, -6, -5, -4, -3, -2, -1, 0,
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
    norm: 1300
};

// Making use of 2nd order filters MAY be useful for peak amplitude stuff:
#[allow(dead_code)]
pub const SAVITZKY_GOLAY_N15_D2: FirFilter = FirFilter {
    offset: 7,
    coef: &[91, 52, 19, -8, -29, -44, -53, -56, -53, -44, -29, -8, 19, 52, 91],
    norm: 6188
};


impl FirFilter {
    #[inline]
    #[must_use] pub fn offset(&self) -> usize {
        self.offset
    }

    #[inline]
    #[allow(clippy::len_without_is_empty)]
    #[must_use] pub fn len(&self) -> usize {
        self.coef.len()
    }

    #[inline]
    #[must_use] pub fn filter(&self, input: &[i32]) -> i32 {
        input.iter().zip(self.coef).fold(0,
            |p, (&x, &y)| p + x * y) / self.norm
    }
}
// ------------
