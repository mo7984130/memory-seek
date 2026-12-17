use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
};

use common_core::util::DeferredFile;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::storage::{Storage, StorageEntry, StorageError};
const CURRENT_USER_FILE: &str = "current";
struct Inner {
    current_user: Option<String>,
    file: Option<DeferredFile<HashMap<String, Value>>>,
}
pub struct FileStorage {
    dir: PathBuf,
    inner: Mutex<Inner>,
}

impl FileStorage {
    pub fn new(dir: impl AsRef<Path>) -> Result<Self, StorageError> {
        let dir = dir.as_ref().to_path_buf();
        let current_user = Self::load_current_user(&dir)?;
        let file = match current_user.as_deref() {
            Some(username) => Some(DeferredFile::load(Self::user_path(&dir, username))?),
            None => None,
        };

        Ok(Self {
            dir,
            inner: Mutex::new(Inner { current_user, file }),
        })
    }

    fn user_path(dir: &Path, username: &str) -> PathBuf {
        dir.join(format!("{username}.json"))
    }

    fn current_path(dir: &Path) -> PathBuf {
        dir.join(CURRENT_USER_FILE)
    }

    fn load_current_user(dir: &Path) -> Result<Option<String>, StorageError> {
        let path = Self::current_path(dir);

        let username = match fs::read_to_string(&path) {
            Ok(v) => v.trim().to_owned(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };

        if username.is_empty() {
            return Ok(None);
        }

        Ok(Some(username))
    }

    fn save_current_user(dir: &Path, username: &str) -> Result<(), StorageError> {
        fs::create_dir_all(dir)?;

        let path = Self::current_path(dir);
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, username)?;
        fs::rename(&tmp, &path)?;

        Ok(())
    }
}

impl Storage for FileStorage {
    fn bind_user(&self, username: &str) -> Result<(), StorageError> {
        let mut inner = self.inner.lock()?;

        if inner.current_user.as_deref() == Some(username) {
            return Ok(());
        }

        // 切换前保存旧用户数据
        if let Some(file) = inner.file.as_ref() {
            file.save()?;
        }

        let file = DeferredFile::load(Self::user_path(&self.dir, username))?;
        Self::save_current_user(&self.dir, username)?;

        inner.current_user = Some(username.to_owned());
        inner.file = Some(file);

        Ok(())
    }

    fn get<T>(&self, key: &str) -> Result<Option<T>, StorageError>
    where
        T: DeserializeOwned,
    {
        let inner = self.inner.lock()?;
        let Some(file) = inner.file.as_ref() else {
            return Ok(None);
        };

        file.with(|data| {
            data.get(key)
                .cloned()
                .map(serde_json::from_value)
                .transpose()
        })
        .map_err(Into::into)
    }

    fn set<T>(&self, key: &str, value: T) -> Result<(), StorageError>
    where
        T: Serialize,
    {
        let value = serde_json::to_value(value)?;

        let inner = self.inner.lock()?;
        let file = inner
            .file
            .as_ref()
            .ok_or_else(|| io::Error::other("未绑定用户"))?;

        file.update(|data| {
            data.insert(key.to_owned(), value);
        });

        Ok(())
    }

    fn set_many<I>(&self, entries: I) -> Result<(), StorageError>
    where
        I: IntoIterator<Item = StorageEntry>,
    {
        let inner = self.inner.lock()?;
        let file = inner
            .file
            .as_ref()
            .ok_or_else(|| io::Error::other("未绑定用户"))?;

        file.update(|data| {
            for entry in entries {
                data.insert(entry.key, entry.value);
            }
        });

        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), StorageError> {
        let inner = self.inner.lock()?;

        if let Some(file) = inner.file.as_ref() {
            file.update(|data| {
                data.remove(key);
            });
        }

        Ok(())
    }

    fn remove_many<I, K>(&self, keys: I) -> Result<(), StorageError>
    where
        I: IntoIterator<Item = K>,
        K: AsRef<str>,
    {
        let inner = self.inner.lock()?;

        if let Some(file) = inner.file.as_ref() {
            file.update(|data| {
                for key in keys {
                    data.remove(key.as_ref());
                }
            });
        }

        Ok(())
    }

    fn flush(&self) -> Result<(), StorageError> {
        let inner = self.inner.lock()?;

        if let Some(file) = inner.file.as_ref() {
            file.save()?;
        }

        Ok(())
    }
}
