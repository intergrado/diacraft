//! `orgchart.export` through the MCP tools writes the CSV file of a chart's people in UTF-16 little-endian with its mark.

use serde_json::json;

use crate::{call, talk, tool_json};

#[test]
fn command_run_writes_the_people_of_a_chart_as_utf16_with_its_mark() {
    let dir = std::env::temp_dir().join(format!("diacraft-mcp-org-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("people.csv");
    let run = |id, command: &str, params| call(id, "command_run", json!({"id": command, "params": params}));
    let replies = talk(&[
        run(1, "file.new", json!({"template": "organization_chart_wizard"})),
        run(2, "shape.drop", json!({"master": "orgchart.executive", "page": 1, "x": 4.25, "y": 9.0})),
        run(3, "orgchart.export", json!({"path": out})),
    ]);
    let answer = tool_json(&replies[2]);
    assert_eq!(answer["positions"], 1, "{answer}");
    let bytes = std::fs::read(&out).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(bytes.get(..2), Some(&[0xff, 0xfe][..]), "the mark of UTF-16 little-endian");
    assert_eq!(answer["bytes"], bytes.len(), "{answer}");
    let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().map(|&pair| u16::from_le_bytes(pair)).collect();
    let text = String::from_utf16(&units).unwrap();
    assert!(text.starts_with("Unique_ID,Calendar,Department,E-Mail,Name,Telephone,Title,Reports_To,Master_Shape\r\n"), "{text:?}");
}
