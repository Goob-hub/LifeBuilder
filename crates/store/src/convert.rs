use jiff::{Timestamp};
use reflect_core::error::{CoreError, storage_err};

/// Used to format timestamps into strings for sql. Use this with every read & write involving timestamps for consistency.
pub(crate) fn timestamp_to_sql(ts: Timestamp) -> String {
    format!("{ts:.6}")
}   

/// Used to parse timestamps from strings.
pub(crate) fn timestamp_from_sql(ts: &str) -> Result<Timestamp, CoreError>{
    ts.parse().map_err(storage_err)
}