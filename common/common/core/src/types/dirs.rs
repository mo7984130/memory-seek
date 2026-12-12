use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Dirs {
    pub data: PathBuf,
    pub tmp: PathBuf,
    pub cache: PathBuf,
}
impl Dirs {
    pub fn create_all(&self) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(&self.data)?;
        std::fs::create_dir_all(&self.tmp)?;
        std::fs::create_dir_all(&self.cache)?;
        Ok(())
    }
}
