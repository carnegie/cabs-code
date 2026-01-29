use crate::util::dft::DFTBuffer;
use crate::util::dft::WindowFunction;
use crate::meta::Clock;
use super::Stamp;
use std::io;

/* blurb...
    // DFT buffers to calculate Fourier coefficients corresponding to spectral peaks
    // related to marker signals. The exact use differs between clock generations:
    // For generation 1 clocks, we are only interested in identifying the presence or absence of
    // the marker signal, so estimating the exact marker signal amplitude is not as important;
    // however the exact frequency of the signal is only approximately known. Hence, it makes
    // sense to stack a number of adjacent frequency bins and use a Flattop window during spectral
    // estimation to average over a narrow band of the spectrum instead of just focusing on a
    // single frequency bin.
    // For genration 2 clocks, in addition to identifying the presence or absence of the marker
    // signal, we are trying to model it as close as possible for subsequent removal to clean
    // up the underlying signal in preparation of BCD timestamp decoding. We therefore do
    // not average over adjacent frequency bins, but calculate only a single Fourier coefficient
    // for each spectral peak of interest, using a low-leakage Hanning window.
    // For sufficiently accurate modeling of the signal, which has the shape of a distorted
    // sine wave, it is necessary to include the 3rd harmonic.
*/
const BUF_LEN: usize = super::RESAMPLING_RATE * 60;

// Thresholds for BCD bit decoding
// Originally: 1.5 and 3.0 or so ...
const MAX_ZERO: f64 = 1.4;
const MIN_ONE: f64 = 1.9;



pub struct MinuteStamper {
    // DFT buffers to calculate Fourier coefficients corresponding to components of the marker signal.
    // For generation 1 clocks, this array corresponds to a number of neighboring frequency
    // bins within a narrow band around the fundamental of the marker signal.
    //
    // For generation 2 clocks, this array holds two elements corresponding to a single spectal
    // bin each, corresponding to the fundamental and to the 3rd harmonic of a 4-second period
    // marker signal.
    marker_buf: Box<[DFTBuffer<BUF_LEN>]>,

    // DFT buffer to calculate Fourier coefficient corresponding to the fundamental frequency
    // of the one-second pulses, i.e. a one-second sine wave. Used as a reference to compare
    // marker signal component's amplitudes to.
    second_buf: DFTBuffer<BUF_LEN>,

    // array holding corrected time series "reduced?"
    corrected: Vec<f64>,

    // array holding estimated pulse size metrics for BCD decoding
    pulse_sizes: Vec<f64>,

    // hmm why here?
    discriminator_threshold: f64,

    // should the resampled minute be also held here?
    resampled: Vec<f64>,

    clock: Clock
}


impl MinuteStamper {
    pub fn new(clock: &Clock) -> Self {
        let resampled = Vec::new();
        let corrected = Vec::new();
        let pulse_sizes = Vec::new();
        match *clock {
            Clock::Gen1 { discriminator_cpm, discriminator_extra_bins, discriminator_threshold, .. } => {
                let mut marker_buf = Vec::new();
                let start = discriminator_cpm - discriminator_extra_bins;
                let end = discriminator_cpm + discriminator_extra_bins;
                let range = start ..= end;
                for freq in range {
                    marker_buf.push(DFTBuffer::new(freq, WindowFunction::Flattop));
                }
                Self {
                    marker_buf: marker_buf.into(),
                    second_buf: DFTBuffer::new(60, WindowFunction::Flattop),
                    corrected,
                    pulse_sizes,
                    discriminator_threshold,
                    resampled,
                    clock: clock.clone()
                }
            },
            Clock::Gen2 { .. } => {
                let marker_buf: [DFTBuffer::<BUF_LEN>; 2] = [
                    DFTBuffer::new(15, WindowFunction::Hann),
                    DFTBuffer::new(45, WindowFunction::Hann)
                ];
                //marker_buf[0].dump();
                Self {
                    marker_buf: marker_buf.into(),
                    second_buf: DFTBuffer::new(60, WindowFunction::Hann),
                    corrected,
                    pulse_sizes,
                    discriminator_threshold: 0.0, // TODO
                    resampled,
                    clock: clock.clone()
                }
            }
        }
    }


    // Internal function: Load the internal buffer with a preliminariliy
    // resampled time series covering one minute of the timing signal.
    pub fn load_resampled(&mut self, samples: &[i32], mark_positions: &[usize], _offset: usize) {
        self.resampled.clear();

        assert!(mark_positions.len() > 1 && mark_positions.len() <= 61);
//        let input_len = mark_positions.last().unwrap() - mark_positions.first().unwrap();

        // Loop over 60 seconds of the time signal (intervals beween 61 mark positions):
        for window in mark_positions.windows(2) {
            assert!(window[1] > window[0]);
            let source_len = window[1] - window[0];
            let rate_ratio = source_len as f64 / super::RESAMPLING_RATE as f64;
            // warning: no anti-aliasing here, make sure RESAMPLING_RATE is reasonable
            //println!("> rate_ratio = {rate_ratio}");
            let subset_samples = &samples[window[0]..window[1]];

            // Resample one second of the time signal:
            for i in 0 .. super::RESAMPLING_RATE {
                let x = i as f64 * rate_ratio;
                let y = f64::from(subset_samples[x as usize]); // nearest neighbor - may upgrade to linear or such later
                self.resampled.push(y);
            }
        }
        let n = mark_positions.len() - 1;
        // Consistency check -- must never fail:
        assert!(self.resampled.len() == super::RESAMPLING_RATE * n);
    }







    /// This is the routine that re-examines pulses and the raw time series of a prospective minute.
    /// It creates a temporary copy of a subset of the time series, resampled based on the mark picks.
    /// It then examines this resampled time series to do stuff like fourier analysis to detect
    /// the presence of the 4s signal; it matches that signal and subtracts it to clean the time series
    /// before attempting to extract BCD time stamp information.
    /// 
    /// IDEA: TODO: re-test that start and end of minute look like minute markers and nothing inbetween
    /// does. This would allow tossing of messed up minutes.
    pub fn proc(&mut self, count_marker: usize) -> (Stamp, f64) {
        // helper function
        fn median_pulse_size(pulses: &[f64]) -> f64 {
            let mut temp = Vec::new();
            for &s in pulses {
                temp.push(s as i32); // to make sortable
            }
            temp.sort_unstable();
            let median = temp[temp.len() / 2];
            // TODO explore using lower cutoff than median, taking into account that min #bits must be zero
            f64::from(median)
        }

        let resampled = &self.resampled;
        // Setup work to get a demeaned buffer: (FIXME rather clunky)
        assert!(!resampled.is_empty());
        let input: &[f64; BUF_LEN] = resampled.first_chunk().unwrap();
        let mut buffer = [0f64; BUF_LEN];
        let avg = DFTBuffer::<BUF_LEN>::demean(&mut buffer, input);

        let second_comp = self.second_buf.dft(&buffer);
        let second_psd = second_comp.norm_sqr();

        match self.clock {
            Clock::Gen1 { .. } => {
                let mut marker_psd = 0.0;
                for buf in &mut self.marker_buf {
                    marker_psd += buf.dft(&buffer).norm_sqr();
                }
                marker_psd /= self.marker_buf.len() as f64;


                // discriminator may be calculated as a power ratio or an amplitude ratio.
                // Older versions used a power ratio, but I got the impression that amplitude ratios
                // show slightly less variance within the two mixed-in distributions.
                // To switch back to power ratios, remove the square-root taking in the following line:
                let discriminator = marker_psd.sqrt() / second_psd.sqrt();
                let discriminator = discriminator as f32; // no need for super high precision from here on

                // TODO remove leftover ampl_rat discriminator estimation:
                let ampl_rat = marker_psd / second_psd; // take square roots here?
                let has_marker_signal = ampl_rat > self.discriminator_threshold;
                // FIXME: either write this stuff to a file or what...
                println!("{ampl_rat:8.5} {discriminator} {:8.5} # ampl_rat", f64::from(has_marker_signal)*self.discriminator_threshold);

                // Only for plotting:
                self.corrected.clear();
                self.corrected.extend_from_slice(resampled); // TODO: remove avg also here??? or not at all?

                // --------- EXPERIMENTAL --------
                // find hour marker!!!
                let is_hour_mark = count_marker > 50;
                let stamp = Stamp::from_markers(is_hour_mark, has_marker_signal);
                let stamp = stamp.set_disciminator(discriminator);
                (stamp, 0.0)
            },
            Clock::Gen2 { .. } => {
                // Calculate Discrete Fourier Transforms for three target frequencies:
                // 1/4 Hz component: 15 cycles in 60 seconds (1st harmonic of 4-second sine signal)
                let component_1_4 = self.marker_buf[0].dft(&buffer);
                // 3/4 Hz component: 45 cycles in 60 seconds (3rd harmonic of 4-second sine signal)
                let component_3_4 = self.marker_buf[1].dft(&buffer);
                // 4/4 Hz component: 60 cycles in 60 seconds (1st harmonic of second-pulses)

                // The amplitude ratio between the 1/4 Hz and 4/4 Hz components provides a
                // rather robust indicator to detect the presence of the 4-second sine signal:
                //let amplitude_ratio = component_1_4.norm_sqr() / component_4_4.norm_sqr();
                //let has_4s_signal = amplitude_ratio > THRESHOLD_1_TO_4_SECOND_AMPLITUDE_RATIO;

//                const THRESHOLD_1_TO_4_SECOND_AMPLITUDE_RATIO: f64 = 4.0; // formerly 1.0
                const THRESHOLD_1_TO_4_SECOND_AMPLITUDE_RATIO: f64 = 2.5; // formerly 1.0

                let amplitude_ratio = component_1_4.norm_sqr() / second_psd;
                let has_4s_signal = amplitude_ratio > THRESHOLD_1_TO_4_SECOND_AMPLITUDE_RATIO;

                // If a 4-second sine signal has been found to be present, remove it
                // by subtraction of a modeled 4-second signal based on its previosuly
                // estimated 1st and 3rd hamronics. (The 4-second signal has the shape of
                // a distorted sine; the use of two harmonics was found to be necessary
                // to model it sufficiently well.)
                self.corrected.clear();
                self.corrected.extend_from_slice(resampled); // TODO: remove avg also here??? or not at all?
                if has_4s_signal {
                    let components = [
                        (15, component_1_4), // FIXME component frequencies...
                        (45, component_3_4)
                    ];
                    self.second_buf.remove_components(&mut self.corrected, &components[..], avg);
                }

                self.estimate_pulse_sizes();
                let median = median_pulse_size(&self.pulse_sizes);

                // EXPERIMENTAL
                // TODO check for hour mark!!
                let is_hour_mark = count_marker > 50;
                let mut stamp = Stamp::from_markers(is_hour_mark, has_4s_signal);
                //println!("{amplitude_ratio} {has_4s_signal} # 4S SIGNAL");
                //if !self.disable_bcd { // switch that allows disabling of BCD time stamps for testing
                    // TODO: following contains two "magic values" that may need configurability
                let (max_zero, min_one) = (median * MAX_ZERO, median * MIN_ONE);

                stamp = stamp.decode_bcd(&self.pulse_sizes, max_zero, min_one);

                let discriminator = amplitude_ratio as f32; // HACK
                let stamp = stamp.set_disciminator(discriminator);

                //}

                (stamp, median)
            }
        }
    }

    fn estimate_pulse_sizes(&mut self) {
        // TODO confirm chunks won't return partial chunks
        self.pulse_sizes.clear();
        let scale = (super::RESAMPLING_RATE / 2) as f64;
        for window in self.corrected[super::PULSE_BOUNDARY..].chunks(super::RESAMPLING_RATE) {
            let mut min = (0, window[0]);
            let mut max = (0, window[0]);
            for (i, &s) in window.iter().enumerate() {
                if s < min.1 { min = (i, s) }
                if s > max.1 { max = (i, s) }
            }
            let width = min.0 as f64 - max.0 as f64;
            let height = max.1 - min.1;
            self.pulse_sizes.push(width * height / scale);
        }
    }


    // insert stuff for plotting fitted functions
    pub fn plot<W: io::Write>(&self, mut w: W, offset: usize, median: f64, x_scale: f64) -> io::Result<()> {
        let display_scale = x_scale; // FIXME
        let min_one = MIN_ONE * median;
        let max_zero = MAX_ZERO * median;
        let x_width = (self.corrected.len() as f64 * display_scale) as usize;
        writeln!(w, "{} {} {} {}", offset + super::PULSE_BOUNDARY, 0, median, 0)?;
        writeln!(w, "{} {} {} {}", offset + super::PULSE_BOUNDARY + x_width, 0, median, 0)?;
        writeln!(w)?;

        for (n, window) in self.corrected[super::PULSE_BOUNDARY..].chunks(super::RESAMPLING_RATE).zip(&self.pulse_sizes).enumerate() {
            let one = *window.1 > min_one;
            let one = if one { min_one } else { max_zero };
            let one = if *window.1 < 0.5 * median { -median } else { one };   // detect gaps

            writeln!(w, "# n={n}")?;
            for (i, s) in window.0.iter().enumerate() {
                let x = ((n * super::RESAMPLING_RATE + i + super::PULSE_BOUNDARY) as f64 * display_scale) as usize;

                writeln!(w, "{} {s} {} {one}", offset + x, window.1)?; // TODO de-calcify
            }
        }

        writeln!(w)?;    
        Ok(())
    }


}


