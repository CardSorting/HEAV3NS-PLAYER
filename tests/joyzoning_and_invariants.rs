use std::fs;
use std::path::{Path, PathBuf};

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).expect("read_dir");
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_rs_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

#[test]
fn test_zero_unwrap_in_src() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files);
    assert!(!files.is_empty());

    let mut violations = Vec::new();
    for file in files {
        let content = fs::read_to_string(&file).expect("read");
        for (idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if line.contains(".unwrap()") || line.contains(".expect(") {
                violations.push(format!("{}:{}: {}", file.display(), idx + 1, trimmed));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Found panic-prone .unwrap()/.expect() in src/:\n{}",
        violations.join("\n")
    );
}

#[test]
fn test_five_zone_joyzoning_layer_headers_and_dependencies() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files);

    for file in files {
        let rel = file
            .strip_prefix(&src_dir)
            .expect("strip")
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(&file).expect("read");
        let first_line = content.lines().next().unwrap_or("");

        let expected_layer = if rel.starts_with("plumbing/") || rel.starts_with("personas/") {
            "// [LAYER: PLUMBING]"
        } else if rel.starts_with("domain/") {
            "// [LAYER: DOMAIN]"
        } else if rel.starts_with("infrastructure/") {
            "// [LAYER: INFRASTRUCTURE]"
        } else if rel.starts_with("core/") {
            "// [LAYER: CORE]"
        } else {
            "// [LAYER: UI]"
        };

        assert_eq!(
            first_line.trim(),
            expected_layer,
            "File {rel} missing exact layer header {expected_layer}"
        );

        // Enforce strict downward-only Joyzoning imports
        if rel.starts_with("plumbing/") || rel.starts_with("personas/") {
            for forbidden in ["crate::domain", "crate::infrastructure", "crate::core", "crate::ui"] {
                assert!(
                    !content.contains(forbidden),
                    "PLUMBING file {rel} illegally imports {forbidden}"
                );
            }
        } else if rel.starts_with("domain/") {
            for forbidden in ["crate::infrastructure", "crate::core", "crate::ui"] {
                assert!(
                    !content.contains(forbidden),
                    "DOMAIN file {rel} illegally imports {forbidden}"
                );
            }
        } else if rel.starts_with("core/") {
            for forbidden in ["crate::infrastructure", "crate::ui"] {
                assert!(
                    !content.contains(forbidden),
                    "CORE file {rel} illegally imports {forbidden}"
                );
            }
        }
    }
}
