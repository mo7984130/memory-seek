use common_core::time::DateTime;
use serde::{Deserialize, Serialize};

use crate::cursor::Cursor;

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct TimeIdCursor<I = i64> {
    pub time: DateTime,
    pub id: I,
}
impl Cursor for TimeIdCursor {}

#[cfg(feature = "orm")]
mod orm {
    use sea_orm::{
        ColumnTrait, Condition, EntityTrait, Order, QueryFilter, QueryOrder, Select, Value,
    };

    use crate::cursor::TimeIdCursor;

    impl<I: Clone + Into<Value>> TimeIdCursor<I> {
        /// 生成 keyset 过滤条件；`time_order` / `id_order` 需与查询的 ORDER BY 一致。
        pub fn keyset_condition<C: ColumnTrait>(
            &self,
            time_col: C,
            id_col: C,
            time_order: Order,
            id_order: Order,
        ) -> Condition {
            let time_cond = match time_order {
                Order::Asc => time_col.gt(self.time),
                Order::Desc => time_col.lt(self.time),
                _ => panic!("仅支持Asc 和 Desc"),
            };
            let id_cond = match id_order {
                Order::Asc => id_col.gt(self.id.clone()),
                Order::Desc => id_col.lt(self.id.clone()),
                _ => panic!("仅支持Asc 和 Desc"),
            };

            Condition::any()
                .add(time_cond)
                .add(Condition::all().add(time_col.eq(self.time)).add(id_cond))
        }
    }

    /// 为 `Select` 同时应用 `(time, id)` 的 ORDER BY 和游标过滤条件。
    pub trait TimeIdCursorQueryExt<E: EntityTrait>: Sized {
        fn apply_time_id_cursor<I>(
            self,
            cursor: Option<&TimeIdCursor<I>>,
            time_col: E::Column,
            id_col: E::Column,
            time_order: Order,
            id_order: Order,
        ) -> Self
        where
            I: Clone + Into<Value>,
            E::Column: Clone;
    }

    impl<E: EntityTrait> TimeIdCursorQueryExt<E> for Select<E> {
        fn apply_time_id_cursor<I>(
            self,
            cursor: Option<&TimeIdCursor<I>>,
            time_col: E::Column,
            id_col: E::Column,
            time_order: Order,
            id_order: Order,
        ) -> Self
        where
            I: Clone + Into<Value>,
            E::Column: Clone,
        {
            let mut query = self
                .order_by(time_col.clone(), time_order.clone())
                .order_by(id_col.clone(), id_order.clone());

            if let Some(cursor) = cursor {
                query =
                    query.filter(cursor.keyset_condition(time_col, id_col, time_order, id_order));
            }

            query
        }
    }
}
#[cfg(feature = "orm")]
pub use orm::*;
