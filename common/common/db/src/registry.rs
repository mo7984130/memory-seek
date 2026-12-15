use std::pin::Pin;

use common_core::contextual::ContextualResult;
use sea_orm::DatabaseConnection;

pub struct SchemaPrefix(pub &'static str);

#[linkme::distributed_slice]
pub static SCHEMA_PREFIXES: [SchemaPrefix] = [..];

#[macro_export]
macro_rules! scheme_register {
    () => {
        #[linkme::distributed_slice(common_db::SCHEMA_PREFIXES)]
        static SCHEMA_PREFIX: $crate::SchemaPrefix = $crate::SchemaPrefix(env!("CARGO_PKG_NAME"));
    };
}

pub type InitIndexFuture<'a> = Pin<Box<dyn Future<Output = ContextualResult<()>> + Send + 'a>>;
pub type InitIndexFn = for<'a> fn(&'a DatabaseConnection) -> InitIndexFuture<'a>;
#[linkme::distributed_slice]
pub static INIT_INDEXES: [InitIndexFn] = [..];
#[macro_export]
macro_rules! register_index_init {
    ($static_name:ident, $func:path) => {
        #[linkme::distributed_slice($crate::INIT_INDEXES)]
        static $static_name: $crate::InitIndexFn = {
            fn wrapper<'a>(
                db: &'a $crate::sea_orm::DatabaseConnection,
            ) -> $crate::InitIndexFuture<'a> {
                ::std::boxed::Box::pin($func(db))
            }
            wrapper
        };
    };
}
