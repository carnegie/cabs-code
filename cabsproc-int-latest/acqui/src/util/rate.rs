#![allow(clippy::float_cmp)]

use std::fmt;
use std::cmp;


// Neither num nor den are allowed to be zero.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    pub num: u32,
    pub den: u32,
}

impl Rate {
    pub fn new(num: u32, den: u32) -> Rate {
        assert!(num > 0 && den > 0);
        Rate {
            num,
            den,
        }
    }

    pub fn from_freq(freq: u32) -> Rate {
        assert!(freq > 0);
        Rate {
            num: freq,
            den: 1,
        }
    }

    pub fn from_period(period: u32) -> Rate {
        assert!(period > 0);
        Rate {
            num: 1,
            den: period,
        }
    }

    pub fn freq(self) -> f64 {
        f64::from(self.num) / f64::from(self.den)
    }

    pub fn freq_x<T: From<u32> + ::std::ops::Div>(self) -> <T as ::std::ops::Div>::Output {
        let num = T::from(self.num);
        let den = T::from(self.den);
        num / den
    }

    pub fn from_real(startx: f64, maxden: u64) -> Rate {
        // println!("input: {}", startx);

        // TODO: reject 0 or any negative numbers?

        // initialize matrix
        let mut m00 = 1u64;
        let mut m01 = 0u64;
        let mut m10 = 0u64;
        let mut m11 = 1u64;

        let mut x = startx;

        // loop finding terms until denom gets too big
        let mut ai = x as u64; // ????
        while m10 * (ai) + m11 <= maxden {
            // while (m[1][0] *  ( ai = (long)x ) + m[1][1] <= maxden) {
            let t = m00 * ai + m01;
            m01 = m00;
            m00 = t;
            let t = m10 * ai + m11;
            m11 = m10;
            m10 = t;
            if x == ai as f64 {
                break;
            } // AF: divisor by zero ???
            x = 1f64 / (x - ai as f64);
            if x > 2147483647_f64 /* 0x7fffffff as f64 */ {
                break;
            }   // AF: representation failure
            if x == ai as f64 {
                break;
            }   // AF: division by zero ???
            ai = x as u64;
        }

        // now remaining x is between 0 and 1/ai
        // approx as either 0 or 1/m where m is max that will fit in maxden
        // first try zero
        let rate0 = Rate {
            num: m00 as u32,
            den: m10 as u32,
        };
        let error0 = startx - m00 as f64 / m10 as f64;
        // println!("{}/{}, error = {}", m00, m10, error0);

        // now try other possibility
        ai = (maxden - m11) / m10;
        m00 = m00 * ai + m01;
        m10 = m10 * ai + m11;
        let rate1 = Rate {
            num: m00 as u32,
            den: m10 as u32,
        };
        let error1 = startx - m00 as f64 / m10 as f64;
        // println!("{}/{}, error = {}", m00, m10, error1);
        if error0 <= error1 {
            rate0
        } else {
            rate1
        }
    }

    /// A realistic method would look more like this:
    pub fn from_real_safe(freq: f64) -> Option<(Rate, f64)> {
        // or include a better type?
        if !freq.is_finite() || freq == 0f64 {
            return None;
        }   // exclude NaN and +/-inf
        let rate = Rate::from_real(freq, 10000); // !
        Some((rate, 0.0001))  // !
    }
}


impl fmt::Display for Rate {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{} Hz", self.num)
        } else {
            write!(f, "{}/{} Hz", self.num, self.den)
        }
    }
}


impl cmp::PartialOrd for Rate {
    fn partial_cmp(&self, other: &Self) -> Option<cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl cmp::Ord for Rate {
    fn cmp(&self, other: &Self) -> cmp::Ordering {
        let a = self.num * other.den;
        let b = self.den * other.num;
        a.cmp(&b)
    }
}
