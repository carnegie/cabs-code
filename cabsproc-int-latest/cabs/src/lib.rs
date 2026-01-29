//! Carnegie Analog Broadband Seismograph (CABS) data processing library.

#![allow(clippy::cast_precision_loss)]
#![allow(clippy::comparison_chain)]
#![allow(clippy::must_use_candidate)]

pub mod config;
pub mod wtmseed;
pub mod chunk;
pub mod time;
pub mod interpol;

pub mod integrator;

pub mod input;
pub use self::input::U16Reader;
pub use acqui::util::Source;

pub mod util;
pub use self::util::Interpolate;

pub mod report;


// ----------

use std::marker::PhantomData;
#[derive(Debug, Clone, Copy)]
struct InvariantLifetime<'id>(std::marker::PhantomData<*mut &'id ()>);

impl<'id> InvariantLifetime<'id> {
    fn new() -> InvariantLifetime<'id> {
        InvariantLifetime(PhantomData)
    }
}
