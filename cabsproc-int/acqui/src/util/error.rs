//use std::error;
use std::fmt;

//type Result<T> = ::std::result::Result<T, DecError>;

#[derive(Debug)]
pub enum DecError {
    BufferOverrun,
    NoMatch,
}

impl fmt::Display for DecError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            DecError::BufferOverrun => write!(f, "Buffer overrun"),
            DecError::NoMatch => write!(f, "No match"),
        }
    }
}
