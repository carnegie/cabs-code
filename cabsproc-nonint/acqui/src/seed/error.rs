//! Index-building related error handling.

use std::result;
use std::error;
use std::fmt;

/// A specialized `Result` type for Index operations.
///
/// This type is loosely modeled after `std::io::Result`.
pub type Result<T> = result::Result<T, Error>;

/// An error caused by an Index operation.
#[derive(Debug)]
pub enum Error {
    StationCollision,
}


impl fmt::Display for Error {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Error::StationCollision => write!(fmt, "station identifier collision"),
        }
    }
}


impl error::Error for Error {}
