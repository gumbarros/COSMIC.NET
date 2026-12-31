use std::process::Command;

use cosmic_protocol::{decode, encode};

#[test]
fn shared_fixtures_match_contract_and_encode_canonically() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new("python3")
        .arg(root.join("tools/protocol_vectors.py"))
        .arg("--format")
        .arg("tsv")
        .current_dir(&root)
        .output()
        .expect("python3 and shared-vector helper are required");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("TSV is UTF-8");
    let mut count = 0;
    for line in stdout.lines() {
        let mut fields = line.split('\t');
        let name = fields.next().expect("name field");
        let valid = fields.next().expect("valid field") == "1";
        let hex = fields.next().expect("hex field");
        assert!(fields.next().is_none(), "unexpected TSV field for {name}");
        let mut bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex byte"))
            .collect::<Vec<_>>();
        match decode(&bytes) {
            Ok(frame) if valid => assert_eq!(encode(&frame).unwrap(), bytes, "fixture {name}"),
            Err(_) if !valid => {}
            Ok(_) => panic!("invalid fixture accepted: {name}"),
            Err(error) => panic!("valid fixture rejected ({name}): {error}"),
        }
        for offset in 0..bytes.len() {
            bytes[offset] ^= 0x80;
            if let Ok(frame) = decode(&bytes) {
                assert_eq!(
                    encode(&frame).unwrap(),
                    bytes,
                    "mutation of {name} at {offset}"
                );
            }
            bytes[offset] ^= 0x80;
        }
        count += 1;
    }
    assert_eq!(count, 120);
}
