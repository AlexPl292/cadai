use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub type Bundle = BTreeMap<PathBuf, Vec<u8>>;

pub fn prepare(_root: &Path) -> Result<BTreeMap<u64, Bundle>, String> {
    todo!()
}
