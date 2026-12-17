use cad_evals::usage::codex_usage;

const START: &str = r#"{"type":"turn.started"}"#;
const END: &str = r#"{"type":"turn.completed","usage":{"input_tokens":12,"cached_input_tokens":5,"output_tokens":3}}"#;

#[test]
fn counts_turns() {
    let events = format!("{START}\n{{\"type\":\"item.completed\"}}\n{END}\n{START}\n{END}\n");
    let u = codex_usage(&events).unwrap();
    // Two identical turns, each with 12 inputs (including 5 cached) and 3 outputs.
    assert_eq!((u.turns, u.input, u.output), (2, 24, 6));
}

#[test]
fn rejects_bad_streams() {
    for bad in [
        "oops",
        "{}",
        START,
        r#"{"type":"turn.failed"}"#,
        r#"{"type":"turn.completed"}"#,
        &END.replace("12", "-1"),
        &END.replace("3", "null"),
        &END.replace("12", &u64::MAX.to_string()),
    ] {
        let err = codex_usage(&format!("{START}\n{END}\n{START}\n{bad}")).unwrap_err();
        assert!(err.contains("line 4"), "{err}");
    }
    for events in ["", START] {
        assert!(codex_usage(events).unwrap_err().contains("EOF"));
    }
    assert!(codex_usage(END).unwrap_err().contains("line 1"));
}
