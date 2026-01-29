use num_complex::Complex;

// ----

pub enum WindowFunction {
    Hann,
    Flattop
}

fn hann_window(buffer: &mut [Complex<f64>]) -> f64 {
    //let len = buffer.len();
    //let buffer = &mut buffer[len / 2..]; // only 2nd half of buffer

    let len = buffer.len(); // -1 ???
    let rate = 2.0 * std::f64::consts::PI / len as f64;

    let mut sum = 0.0;
    for (i, s) in buffer.iter_mut().enumerate() {
        let omega = rate * i as f64;
        let w = 0.5 * (1.0 - omega.cos());
        *s *= w;  // apply window function
        sum += w;
    }
    len as f64 / sum // calculate correction factor (missing x2?)
}

fn flattop_window(buffer: &mut [Complex<f64>]) -> f64 {
    const A0: f64 =	0.215_578_95;
    const A1: f64 =	0.416_631_58;
    const A2: f64 =	0.277_263_158;
    const A3: f64 =	0.083_578_947;
    const A4: f64 =	0.006_947_368;

    let len = buffer.len(); // -1 ???
    let rate = 2.0 * std::f64::consts::PI / len as f64;

    let mut sum = 0.0;
    for (i, s) in buffer.iter_mut().enumerate() {
        let omega = rate * i as f64;
        let cos1 = omega.cos();
        let cos2 = (2.0 * omega).cos();
        let cos3 = (3.0 * omega).cos();
        let cos4 = (4.0 * omega).cos();
        let w = A0 - A1 * cos1 + A2 * cos2 - A3 * cos3 + A4 * cos4;
        *s *= w;  // apply window function
        sum += w;
    }
    len as f64 / sum // calculate correction factor (missing x2?)
}


// ------------------

pub struct DFTBuffer<const N: usize> {
    scale: f64,
    coef: [Complex<f64>; N]
}

// TODO re and im may actually be swapped -- doesn't matter due to only looking at amplitudes here

impl<const N: usize> DFTBuffer<N> {
    // TODO windowing function stuff needs to go in here:
    pub fn new(freq: usize, window: WindowFunction) -> Self {
        let mut coef = [Complex { re: 0f64, im: 0f64 } ; N];

        let rate = freq as f64 / N as f64;
        let angular_rate = rate * 2.0 * std::f64::consts::PI; // TODO conv function
        for (i, c) in coef.iter_mut().enumerate() {
            let omega = i as f64 * angular_rate;
            let (re, im) = omega.sin_cos();
            *c = Complex { re, im };
        }

        let w = match window {
            WindowFunction::Hann => hann_window(&mut coef),
            WindowFunction::Flattop => flattop_window(&mut coef)
        };
        // FIXME: understand origin of factor 2.0
        // Think it stems from positive+negative frequency components
        let scale = 2.0 * w / N as f64;
        // TODO: of course scale could be also incorporated into coefficient table
        Self {
            scale,
            coef
        }
    }

    pub fn dump(&self) {
        for (i, c) in self.coef.iter().enumerate() {
            println!("{i:3} {:10.5} {:10.5}  # DFT", c.re, c.im);
        }
    }


    /// Estimate periodogram for just a single frequency.
    pub fn dft(&self, data: &[f64; N]) -> Complex<f64> {
        let mut sum = Complex {re: 0.0, im: 0.0 };
        for (&c, &d) in self.coef.iter().zip(data) {
            sum += c * d;
        }
        sum * self.scale
    }

    /// Helper function to prepare data for running DFT:
    /// Windowing could also be done inside here instead of DFT...
    pub fn demean(data: &mut [f64; N], input: &[f64; N]) -> f64 {
        let mut sum = 0.0;
        for s in input.iter() {
            sum += s;
        }
        let avg = sum / data.len() as f64;
        for (d, s) in data.iter_mut().zip(input) {
            *d = s - avg;
        }
        avg
    }

    // Internal function: subtract a signal modeled from spectral components
    pub fn remove_components(&self, buf: &mut [f64], components: &[(usize, Complex<f64>)], avg: f64) {
        for (i, s) in buf.iter_mut().enumerate() {
            let y = *s;
            let mut model = avg;
            for component in components {
                let rate = component.0 as f64 / N as f64;
                let angular_rate = rate * 2.0 * std::f64::consts::PI;
                let omega = i as f64 * angular_rate;
                let (sin, cos) = omega.sin_cos();
                model += sin * component.1.re + cos * component.1.im;
            }
            *s = y - model;
        }
    }
}
