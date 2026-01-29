//use crate::time::old_minutes::Minute;
use crate::time::Minute;
use std::collections::VecDeque;
use acqui::util::Source;


// Multiply interpolated values by this before rounding back into integers.
// Reduces roundoff/quantization error. (applying factor x16 reduces by 4 bits).
//const SCALER: f64 = 16.0;

const SCALER: f64 = 2.0;

// optimization: put scaler into (1-tf) and tf
/// Placeholder docs
/// # Panics
/// Should never panic
pub fn calc<T>(minutes: &[Minute], input: &mut dyn Source<Item = T>, rate: u32) -> VecDeque<i32>
    where T: Copy + Into<f64>
{
    let mut v = VecDeque::new();

    for m in minutes {
        if m.position() < input.offset() {
            println!("WARNING: THIS PROBABLY SHOULD PANIC?!");
            continue;
        } // HACK !! shouldn't be necessary!

        #[allow(clippy::cast_precision_loss)]
        let start = m.position() as f64;
        let mut s0 = start;

        // loop over seconds in minute
        for &tick in m.ticks() {
            let s1 = f64::from(tick) + start;
            let p = (s1 - s0) / f64::from(rate);

            // loop over output samples in second
            for i in 0..rate {
                let t = s0 + f64::from(i) * p;
                let tf = t % 1.0;
                #[allow(clippy::cast_possible_truncation)]
                #[allow(clippy::cast_sign_loss)]
                let t0 = t.floor() as usize;
                //              let t1 = t0 + 1;

                // simple linear interpolation:
                //println!("ahem: t0={} offset={}", t0, input.offset());
                let skip = t0 - input.offset();
                input.consume(skip); // FIXME

                let w = input.request(2);
                let w = w.ok().unwrap();  // FIXME !!!
                if w.len() == 2 {
                    let d0: f64 = w[0].into();
                    let d1: f64 = w[1].into();
                    let sample = (1.0 - tf) * d0 + tf * d1;
                    #[allow(clippy::cast_possible_truncation)]
                    v.push_back((sample * SCALER).round() as i32); // or keep as f64?
                } // else error???

                //              println!("{:10.4} 0", t);
                //              println!("{:10.4} 10000", t);
                //              println!("{:10.4} 0", t);
                //              println!("");
            }
            s0 = s1;
        }
    }

    v
}




// ==================================

pub fn calc2<T>(input: &mut dyn Source<Item = T>, _rate: u32) -> VecDeque<i32>
    where T: Copy + Into<i32>
{
    let mut v = VecDeque::new();
    while let Ok(w) = input.request(1) {
        if w.is_empty() {
            break;
        } // FIXME why?
        let sample = w[0].into();
        v.push_back(sample);
        input.consume(1);
    }
    v
}

