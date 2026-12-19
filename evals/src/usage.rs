use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub struct Usage {
    pub turns: usize,
    /// Tool calls the agent made (`claude_usage`, `codex_usage` define the count).
    pub tool_calls: usize,
    pub input: u64,
    pub output: u64,
}

/// Codex items that are a model call in every build.
const CALL_ITEMS: [&str; 3] = ["collab_tool_call", "mcp_tool_call", "web_search"];
/// Codex items that are a model call only without `tool_call` items. With them (code mode),
/// they are actions inside a `tool_call`.
const ACTION_ITEMS: [&str; 2] = ["command_execution", "file_change"];

/// Aggregate per-turn usage from one Codex exec --json session.
///
/// Tool calls are distinct item ids over `item.started` and `item.completed`: `tool_call`
/// and `CALL_ITEMS`, plus `ACTION_ITEMS` when the session has no `tool_call` item.
pub fn codex_usage(events: &str) -> Result<Usage, String> {
    let mut total = Usage::default();
    let mut active = false;
    let mut items: BTreeSet<(String, String)> = BTreeSet::new();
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
            "item.started" | "item.completed" => {
                let item = &event["item"];
                if let (Some(kind), Some(id)) = (item["type"].as_str(), item["id"].as_str()) {
                    items.insert((kind.to_owned(), id.to_owned()));
                }
            }
            _ => {}
        }
    }
    if active || total.turns == 0 {
        return Err("Codex EOF: expected turn.completed with usage".into());
    }
    let code_mode = items.iter().any(|(kind, _)| kind == "tool_call");
    total.tool_calls = items
        .iter()
        .filter(|(kind, _)| {
            let kind = kind.as_str();
            kind == "tool_call"
                || CALL_ITEMS.contains(&kind)
                || (!code_mode && ACTION_ITEMS.contains(&kind))
        })
        .count();
    Ok(total)
}
