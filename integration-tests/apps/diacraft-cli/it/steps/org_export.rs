//! `diacraft-cli run` writes the people of an organization chart as a CSV file in UTF-16 little-endian with its mark (`orgchart.export`).

use serde_json::json;

use crate::{TempDir, cli, s, text};

#[test]
fn run_writes_the_people_of_a_chart_as_utf16_with_its_mark() {
    let dir = TempDir::new("org-export");
    let people = dir.write("people.csv", "Id,Boss,Name,Title\nA,,Zo\u{eb} \u{1d49c},Director\nB,A,\"Costa, Rui\",Manager\n".as_bytes());
    let out = dir.path("out.csv");
    let steps = [
        json!({"command": "file.new", "params": {"template": "organization_chart_wizard"}}),
        json!({"command": "orgchart.import", "params": {"path": s(&people), "mapping": {"identifier": 0, "reports_to": 1, "name": 2, "title": 3}}}),
        json!({"command": "orgchart.export", "params": {"path": s(&out)}}),
    ]
    .map(|step| step.to_string())
    .join("\n");
    let run = cli(&["run", "--commands", "-"], Some(steps.as_bytes()));
    assert!(run.status.success(), "{}", text(&run.stderr));
    let expected = "Unique_ID,Calendar,Department,E-Mail,Name,Telephone,Title,Reports_To,Master_Shape\r\n\
                    A,,,,Zo\u{eb} \u{1d49c},,Director,,0\r\n\
                    B,,,,\"Costa, Rui\",,Manager,A,2\r\n";
    let utf16: Vec<u8> = [0xff, 0xfe].into_iter().chain(expected.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(std::fs::read(&out).unwrap(), utf16);
}
