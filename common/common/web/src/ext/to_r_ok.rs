use common_core::types::R;
use serde::Serialize;

pub trait ToROkExt<T: Serialize, E> {
    /// 将结果中的 `Ok` 值包装为统一响应 `R`，`Err` 原样透传
    fn to_r_ok(self) -> Result<R<T>, E>;
}

impl<T: Serialize, E> ToROkExt<T, E> for T {
    /// 将 `Ok` 值包装为统一响应 `R`，`Err` 原样透传
    #[inline]
    fn to_r_ok(self) -> Result<R<T>, E> {
        Ok(R::ok(self))
    }
}
