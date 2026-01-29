
/// A finite floating point number.
///
/// By assuring that the values strored in this type are finite, it is
/// defining a total ordering over values of this type blah blah.
#[derive(Debug, Clone, Copy)]
pub struct Finite64 {
    value: f64
}


impl Finite64 {
    /// Initializes a new `Finite64` with the value `value`.
    /// #panics
    /// Panics if `value` is not finite. (i.e. Nan or +/-inf)
    pub fn from_f64(value: f64) -> Finite64 {
        assert!(value.is_finite());
        Finite64 { value }
    }


    pub fn try_from_f64(value: f64) -> Result<Finite64, &'static str> {
        if !value.is_finite() {
            return Err("Values assumed to be finite MUST actually be finite!")
        }
        Ok(Finite64 { value })
    }
}

impl PartialEq for Finite64 {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for Finite64 {}

impl PartialOrd for Finite64 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Finite64 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        if self.value < other.value {
            Ordering::Less
        } else if self.value > other.value {
            Ordering::Greater
        } else {
            Ordering::Equal
        }        
    }
}

impl From<Finite64> for f64 {
    fn from(v: Finite64) -> f64 {
        v.value
    }
}


#[test]
fn finite64() {
    let f = Finite64::from_f64(42.12345);
    let a: f64 = f.into();
    println!("{:#?}", f);
    println!("{}", a);
    println!("{}", f64::from(f));
}

/*
#[test]
#[should_panic]
fn finite64_from_nan() {
    let _ = Finite64::from_f64(::std::f64::NAN);
}
*/