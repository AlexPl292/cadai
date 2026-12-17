#[derive(Debug, Default)]
pub struct Usage {
    pub turns: usize,
    pub input: u64,
    pub output: u64,
}

pub fn codex_usage(_events: &str) -> Result<Usage, String> {
    todo!()
}
