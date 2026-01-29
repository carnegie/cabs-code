use std::error;
use std::fmt;
use std::io;
use std::result;


use crate::util::DecError;



/// A convenience type for representing the result of most CSV reader/writer
/// operations.
pub type Result<T> = result::Result<T, Error>;


#[derive(Debug)]
pub enum ParseError {
    BlktError,
    HeadError,
    BufferOverrun,
    ConflictingBlkts,
    InvalidCode,
    BlktCollision,
}

use std::borrow::Cow;

// ===================
#[derive(Debug)]
pub enum Error {
    Parse2(Cow<'static, str>),
    /// An error reported by the SEED parser.
    Parse(ParseError),
    Dec(DecError),
    /// An error originating from reading or writing to the underlying buffer.
    Io(io::Error)
}


impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Error::Parse2(ref msg) => write!(f, "SEED parse error: {}", msg),
            Error::Parse(ref err) => write!(f, "{}", err),
            Error::Dec(ref err) => write!(f, "{}", err),
            Error::Io(ref err) => write!(f, "{}", err),
        }
    }
}

// ============================

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            ParseError::BlktError => write!(f, "Blockette error"),
            ParseError::HeadError => write!(f, "Head error"),
            ParseError::BufferOverrun => write!(f, "Buffer overrun"),
            ParseError::ConflictingBlkts => write!(f, "Conflicting blockettes"),
            ParseError::InvalidCode => write!(f, "Invalid code"),
            ParseError::BlktCollision => write!(f, "Blockette collision"),
        }
    }
}

// ---

impl error::Error for Error {
    fn description(&self) -> &str {
        match *self {
            Error::Parse2(..) => "SEED parse error",
            Error::Parse(..) => "SEED parse error",
            Error::Dec(..) => "SEED decoding error",
            Error::Io(..) => "SEED IO error"
        }
    }

    fn cause(&self) -> Option<&dyn error::Error> {
        match *self {
            Error::Io(ref err) => Some(err),
            _ => None
        }
    }
}


impl From<io::Error> for Error {
    fn from(err: io::Error) -> Error { Error::Io(err) }
}

impl From<ParseError> for Error {
    fn from(err: ParseError) -> Error { Error::Parse(err) }
}

impl From<DecError> for Error {
    fn from(err: DecError) -> Error {Error::Dec(err) }
}
