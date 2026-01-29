pub mod fir;
pub mod dft;
pub mod fit;

/// A one-dimensional interpolator: returns a y value for an x value.
pub trait Interpolate {
    fn get(&mut self, x: f64) -> f64;
}


/// Linearly interpolate between two `y` data points
/// using the fractional distance `x` between them.
#[inline] #[must_use]
pub fn linear(y: &(f64, f64), x: f64) -> f64 {
    debug_assert!((0.0..=1.0).contains(&x));
    y.0 * (1.0 - x) + y.1 * x
}


/// Hermite interpolate in the center of four `y` data
/// points using the fractional distance `x` between the
/// second and third point.
#[inline] #[must_use]
pub fn hermite(y: &(f64, f64, f64, f64), x: f64) -> f64 {
    debug_assert!((0.0..=1.0).contains(&x));
    let x2 = x * x;
    let x3 = x2 * x;
    let h00 = 2.0 * x3 - 3.0 * x2 + 1.0;
    let h10 = x3 - 2.0 * x2 + x;
    let h01 = -2.0 * x3 + 3.0 * x2;
    let h11 = x3 - x2;
    y.0 * h10 + y.1 * h00 + y.2 * h01 + y.3 * h11
}



#[cfg(test)]
mod test {
    // Write out Hermite polynomial coefficients for visualization.
    #[test]
    fn hermite() {
        let rate = 42; // number of points per second

        let mut vn = Vec::new();

        for i in 0..rate {
            let t = (i as f64) / (rate as f64);
            let t2 = t * t;
            let t3 = t2 * t;
            let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
            let h10 = t3 - 2.0 * t2 + t;
            let h01 = -2.0 * t3 + 3.0 * t2;
            let h11 = t3 - t2;
            vn.push((h00, h10, h01, h11));
        }

        for (i, v) in vn.iter().enumerate() {
            let t = (i as f64) / (vn.len() as f64);
            println!("{} {} {} {} {}", t, v.0, v.1, v.2, v.3);
        }
    }
}



// ==============================
// CONVERSION HELPERS

/// Convert a `usize` into a `f64` with no precision loss.
///
/// # Panics
/// Panics if potential precision loss is detected.
#[must_use] pub fn precise_f64_from_usize(value: usize) -> f64 {
    const MAX_SAFE: usize = 1 << f64::MANTISSA_DIGITS;
    assert!(value < MAX_SAFE);
    #[allow(clippy::cast_precision_loss)]
    { value as f64 }
}


// ===========================
// hmm needed?
pub fn u32_delta(lhs: usize, rhs: usize) -> u32 {
    assert!(lhs < rhs);
    let delta = rhs - lhs; // test
    u32::try_from(delta).unwrap()
}




#[allow(unused)]
/// Fit a number of unit lengths into a gap length, returning the best fit count
/// and the absolute misfit.
fn calc_gap_size(gap_size: u32, unit_size: u32) -> (u32, u32) {
    let (count, remainder) = (gap_size / unit_size, gap_size % unit_size);
    if remainder * 2 > unit_size {
        (count + 1, unit_size - remainder)
    } else {
        (count, remainder)
    }
}

#[test]
fn test_calc_gap_size() {
    let res = calc_gap_size(1000, 500);
    println!("{res:?}");
    let res = calc_gap_size(900, 500);
    println!("{res:?}");
    let res = calc_gap_size(1100, 500);
    println!("{res:?}");
}



// ======================


pub trait CastFrom<T> {
    fn cast_from(from: T) -> Self;
}

impl CastFrom<u32> for usize {
    #[inline]
    fn cast_from(from: u32) -> Self {
        #[allow(clippy::as_conversions)] {
            from as Self
        }
    }
}

#[test]
fn test_cast_from() {
    let a = 42u32;
    let b = usize::cast_from(a);
    println!("{a} == {b}");

    let a = 42usize;
    let b = precise_f64_from_usize(a);
    println!("{a} == {b}");

}


// =======================

/// Resets a `Vec` to a specified size `new_len`, filled with the
/// default value of its elements.
pub fn reset_vec<T: Clone + Default>(vec: &mut Vec<T>, new_len: usize) -> &mut Vec<T> {
    vec.clear();
    vec.resize(new_len, T::default());
    vec
}

pub fn clear_vec<T>(vec: &mut Vec<T>) -> &mut Vec<T> {
    vec.clear();
    vec
}

pub trait VecExt {
    fn reset(&mut self, new_len: usize) -> &mut Self;
}

impl<T: Clone + Default> VecExt for Vec<T> {
    fn reset(&mut self, new_len: usize) -> &mut Self {
        self.clear();
        self.resize(new_len, T::default());
        self
    }
}


/*pub fn reset_vec<T: Clone + Default>(vec: &mut Vec<T>, new_len: usize) {
    vec.clear();
    vec.resize(new_len, T::default());
}*/
