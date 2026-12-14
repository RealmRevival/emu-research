#![cfg(feature = "cli")]
use serde_json::{Value, json};
use std::{fs, process::Command};
#[test]
fn cli_round_trip() {
    let root = std::env::temp_dir().join(format!(
        "rr-inventory-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_emu-research"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    };
    let path = root.join("input");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("a.tsv"), "key\tb\n1\t2\n").unwrap();
    assert!(run(&["doctor"]));
    assert!(run(&["inventory", "sample", "1", "input", "old"]));
    assert!(!run(&["inventory", "sample", "1", "input", "old"]));
    assert!(!run(&["inventory", "sample", "1", "input", "input/nested"]));
    fs::write(path.join("a.tsv"), "key\tc\n1\t3\n").unwrap();
    assert!(run(&["inventory", "sample", "2", "input", "new"]));
    assert!(run(&["compare", "old", "new", "changes"]));
    let doc: Value = serde_json::from_slice(&fs::read(root.join("changes")).unwrap()).unwrap();
    let change = &doc["changes"][0];
    assert_eq!(change["status"], "changed");
    assert_eq!(change["new"]["columns"][1], "c");
    let evidence = json!({"game":"sample","build":"1","file":"a.tsv","sha256":change["old"]["sha256"],"claim":"Two columns","kind":"observed","source":"fixture header"});
    fs::write(root.join("note"), evidence.to_string()).unwrap();
    assert!(run(&["verify", "old", "note"]));
    assert!(!run(&["verify", "new", "note"]));
    fs::remove_dir_all(root).unwrap();
}
