use std::fmt;

/// All the ways a liftkit command can fail.
#[derive(Debug, PartialEq)]
pub enum Error {
    /// A required `--flag` was not supplied.
    Missing(&'static str),
    /// A value could not be parsed or is out of range.
    Invalid { what: &'static str, value: String },
    /// Unknown subcommand or option.
    Usage(String),
    /// Reading or writing the log file failed.
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Missing(flag) => write!(f, "missing required option --{flag}"),
            Error::Invalid { what, value } => write!(f, "invalid {what}: '{value}'"),
            Error::Usage(msg) => write!(f, "{msg}"),
            Error::Io(msg) => write!(f, "file error: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
