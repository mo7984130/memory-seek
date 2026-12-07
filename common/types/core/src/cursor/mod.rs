use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use common_core::{
    contextual::{ContextualError, ext::ResultExt},
    ext::result::ToOkExt,
};
use serde::{Serialize, de::DeserializeOwned};

mod time_id_cursor;
pub use time_id_cursor::TimeIdCursor;

pub struct CursorStr(String);

pub trait Cursor: Serialize + DeserializeOwned {
    fn encode(self) -> Result<CursorStr, ContextualError> {
        let bytes = postcard::to_allocvec(&self).contextual_error(
            common_core::contextual::Reason::SerializeFail,
            "序列化游标失败",
        )?;
        CursorStr(URL_SAFE_NO_PAD.encode(bytes)).to_ok()
    }
    fn decode(cursor: CursorStr) -> Option<Self> {
        let bytes = URL_SAFE_NO_PAD.decode(cursor.0).ok()?;
        let this = postcard::from_bytes(&bytes).ok()?;
        Some(this)
    }
}
