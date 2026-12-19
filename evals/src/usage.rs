#[derive(Debug, Default)]
pub struct Usage {
    pub turns: usize,
    pub tool_calls: usize,
    pub input: u64,
    pub output: u64,
}

/// Aggregate per-turn usage from one Codex exec --json session.
pub fn codex_usage(events: &str) -> Result<Usage, String> {
    let mut total = Usage::default();
    let mut active = false;
    for (index, line) in events.lines().enumerate() {
        let error = |reason: &str| format!("Codex line {}: {reason}", index + 1);
        let event: serde_json::Value =
            serde_json::from_str(line).map_err(|e| error(&e.to_string()))?;
        let kind = event["type"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| error("expected event type"))?;
        match kind {
            "turn.started" if !active => active = true,
            "turn.completed" if active => {
                let add = |current: u64, key: &str| {
                    let count = event["usage"][key]
                        .as_u64()
                        .ok_or_else(|| error(&format!("expected unsigned usage.{key}")))?;
                    current
                        .checked_add(count)
                        .ok_or_else(|| error(&format!("{key} overflow")))
                };
                total.input = add(total.input, "input_tokens")?;
                total.output = add(total.output, "output_tokens")?;
                total.turns += 1;
                active = false;
            }
            "turn.started" | "turn.completed" | "turn.failed" | "error" => {
                return Err(error(&format!("unexpected {kind}")));
            }
            _ => {}
        }
    }
    if active || total.turns == 0 {
        return Err("Codex EOF: expected turn.completed with usage".into());
    }
    Ok(total)
}
