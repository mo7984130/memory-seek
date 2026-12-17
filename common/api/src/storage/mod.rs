pub mod impls;

mod auth_storage;
pub use auth_storage::AuthStorage;

use serde::{Serialize, de::DeserializeOwned};

pub use common_core::util::DeferredFileError as StorageError;
pub struct StorageEntry {
    pub key: String,
    pub value: serde_json::Value,
}

impl StorageEntry {
    pub fn new(key: impl Into<String>, value: impl Serialize) -> Result<Self, StorageError> {
        Ok(Self {
            key: key.into(),
            value: serde_json::to_value(value)?,
        })
    }
}

pub trait Storage: Send + Sync + 'static {
    /// 绑定当前操作用户，后续读写落到该用户对应的存储空间。
    fn bind_user(&self, _username: &str) -> Result<(), StorageError> {
        Ok(())
    }

    fn get<T>(&self, key: &str) -> Result<Option<T>, StorageError>
    where
        T: DeserializeOwned;

    fn get_many<T>(&self, keys: &[&str]) -> Result<Vec<Option<T>>, StorageError>
    where
        T: DeserializeOwned,
    {
        keys.iter().map(|key| self.get(key)).collect()
    }

    fn set<T>(&self, key: &str, value: T) -> Result<(), StorageError>
    where
        T: Serialize;

    fn set_many<I>(&self, entries: I) -> Result<(), StorageError>
    where
        I: IntoIterator<Item = StorageEntry>,
    {
        for entry in entries {
            self.set(&entry.key, entry.value)?;
        }

        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), StorageError>;

    fn remove_many<I, K>(&self, keys: I) -> Result<(), StorageError>
    where
        I: IntoIterator<Item = K>,
        K: AsRef<str>,
    {
        for key in keys {
            self.remove(key.as_ref())?;
        }

        Ok(())
    }

    fn flush(&self) -> Result<(), StorageError>;
}
