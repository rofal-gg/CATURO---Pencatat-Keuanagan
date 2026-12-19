use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Db(rusqlite::Error),
    InvalidAmount,
    InvalidTransaction(&'static str),
    InvalidDate,
    TooManyRows(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Db(error) => write!(f, "database error: {error}"),
            Self::InvalidAmount => write!(f, "jumlah tidak valid"),
            Self::InvalidTransaction(field) => write!(f, "{field} tidak valid"),
            Self::InvalidDate => write!(f, "tanggal tidak valid"),
            Self::TooManyRows(count) => write!(f, "terlalu banyak baris: {count} (maksimal 5000)"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}
