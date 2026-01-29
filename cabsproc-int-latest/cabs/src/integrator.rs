use std::io;
use acqui::util::{Source, BufVec};


//type I32Source = Source<Item = i32>;

//type I32Source = Source<Item = Into<f64>>;


pub trait RefInto<T> {
    fn ref_into(&self) -> T;
}

impl RefInto<f64> for i32 {
    fn ref_into(&self) -> f64 {
        f64::from(*self)
    }
}

// ==============

pub struct DcBlockParam {
    alpha: f64
}


impl DcBlockParam {
    /// cutoff: desired -3dB cutoff in Hz
    /// rate: nominal sample rate
    #[must_use]
    pub fn new(rate: f64, cutoff: f64) -> DcBlockParam {
        let wc = 2.0 * ::std::f64::consts::PI * cutoff / rate;
        let alpha = /*1.0 -*/ (-wc).exp();
        println!(">>>> fc = {cutoff} Hz, fs = {rate} Hz => alpha = {alpha}");
        //alpha = 1 - e^(-(Fc / Fs)*2*pi) // 1 - pow (e, -(Fc / Fs) * PI * 2.0);
        DcBlockParam {
            alpha
        }
    }

    pub fn build<'a, T>(&self, source: &'a mut dyn Source<Item = T>) -> DcBlock<'a, T>
        //where T: Into<f64> + Copy + 'a
        where T: 'a + RefInto<f64>
    {
        DcBlock {
            source,
            vec: BufVec::new(1024),
            sum: 0.0,
            alpha: self.alpha
        }
    }
}

// actually, need something like f64::From<&T>



pub struct DcBlock<'a, T>
//    where T: Into<f64> + Copy + 'a
    where T: 'a + RefInto<f64>
{
    source: &'a mut dyn Source<Item = T>,
    vec: BufVec<i32>,
    sum: f64, // yes
    alpha: f64
}

/*
impl<'a, T> DcBlock<'a, T>
//    where T: Into<f64> + Copy + 'a
    where T: 'a + RefInto<f64>
{
    pub fn new(source: &'a mut Source<Item = T>) -> DcBlock<'a, T> {
        // TODO move to init
        let cutoff = 200.0; // desired -3dB cutoff in seconds
        let rate = 100.0; // approximate sample rate (hmm how about putting actual rate in here?)
        let wc = 2.0 * ::std::f64::consts::PI / cutoff / rate;
        let alpha = /*1.0 -*/ (-wc).exp();
        println!(">>>> Tc = {}s, fs = {} => alpha = {}", cutoff, rate, alpha);
        //alpha = 1 - e^(-(Fc / Fs)*2*pi) // 1 - pow (e, -(Fc / Fs) * PI * 2.0);

        DcBlock {
            source,
            vec: BufVec::new(1024),
            sum: 0.0,
            alpha
        }
    }
}
*/

impl<'a, T> Source for DcBlock<'a, T>
//    where T: Into<f64> + Copy + 'a
    where T: 'a + RefInto<f64>
{
    type Item = i32;

    // This is bs:
    fn offset(&self) -> usize {
        self.source.offset() // +1 (delay?)   // doesn't work!!!
    }

    fn consume(&mut self, count: usize) {
        self.vec.consume(count);
        self.source.consume(count);
    }


    fn request(&mut self, count: usize) -> io::Result<&[i32]> {
        // TODO better init on first value?
        //let mut sum = *chunk.samples.first().unwrap() as f64;
        //let avg = chunk.avg();


        if self.vec.avail() < count {
            self.vec.compact();
            let _used = {
                // TODO why did I need this earlier?
                let src = self.source.request(self.vec.max(count))?;

                for s in src {
                    let s = s.ref_into();
                    //let s: f64 = s.into();
                    // let s = s - avg; // ???
                    let temp = self.sum * self.alpha + s;
                    //let out = temp - self.sum; // for DC block
                    let out = self.sum; // for integration
                    self.sum = temp; // reordering this and previous line causes one-sample offset

                    #[allow(clippy::cast_possible_truncation)]
                    self.vec.push(out.round() as i32);
                }

                ::std::cmp::max(src.len(), 3) - 2 // what is this? it's not even used!!!
            };
        }
        Ok(self.vec.get(count))
    }
}


// =======================================================

/*
fn dc_block<'a>(chunk: &Chunk) -> Chunk<'a> {
    let mut samples = Vec::new();
    let mut sum = 0.0;
    //let mut sum = *chunk.samples.first().unwrap() as f64;
    //let avg = chunk.avg();

    let cutoff = 200.0; // desired -3dB cutoff in seconds
    let rate = 100.0; // approximate sample rate (hmm how about putting actual rate in here?)
    let wc = 2.0 * std::f64::consts::PI / cutoff / rate;
    let alpha = /*1.0 -*/ (-wc).exp();
    println!(">>>> Tc = {}s, fs = {} => alpha = {}", cutoff, rate, alpha);
    //alpha = 1 - e^(-(Fc / Fs)*2*pi) // 1 - pow (e, -(Fc / Fs) * PI * 2.0);

    for s in chunk.samples.iter() {
        let s = *s as f64;
//        let s = s - avg; // ???
        let temp = sum * alpha + s;
        let out = temp - sum;
        sum = temp;

        samples.push(out.round() as i32);
    }

    Chunk {
        offset: chunk.offset,
        samples: Cow::Owned(samples),
    }
}
*/
