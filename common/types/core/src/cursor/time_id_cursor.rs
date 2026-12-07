use common_core::time::DateTime;
use serde::{Deserialize, Serialize};

use crate::cursor::Cursor;

#[derive(Serialize, Deserialize, PartialEq, Clone)]
pub struct TimeIdCursor<I = i64> {
    pub time: DateTime,
    pub id: I,
}
impl Cursor for TimeIdCursor {}
