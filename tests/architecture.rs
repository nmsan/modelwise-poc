use std::fs;
use std::path::{Path, PathBuf};

fn files_in(layer: &str) -> Vec<PathBuf> {
    fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir)
            .expect("layer directory is readable")
            .flatten()
        {
            let path = entry.path();

            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
    }

    let mut found = Vec::new();
    walk(
        Path::new("src/modules/discovery").join(layer).as_path(),
        &mut found,
    );

    assert!(!found.is_empty(), "no source found for the {layer} layer");

    found
}

fn assert_never_mentions(layer: &str, forbidden: &[&str]) {
    for file in files_in(layer) {
        let source = fs::read_to_string(&file).expect("source is readable");

        for (number, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");

            for needle in forbidden {
                assert!(
                    !code.contains(needle),
                    "{}:{} — the {layer} layer may not depend on `{needle}`\n    {}",
                    file.display(),
                    number + 1,
                    line.trim()
                );
            }
        }
    }
}

#[test]
fn entities_depend_on_no_other_layer() {
    assert_never_mentions("entities", &["use_cases", "discovery::io", "crate::config"]);
}

#[test]
fn entities_do_not_reach_for_the_framework() {
    assert_never_mentions(
        "entities",
        &["laravel::db", "laravel::http", "laravel::config"],
    );
}

#[test]
fn use_cases_never_reach_for_io() {
    assert_never_mentions(
        "use_cases",
        &[
            "discovery::io",
            "laravel::db::table",
            "laravel::http::client",
            "PostgresTalent",
        ],
    );
}

#[test]
fn every_action_lives_in_the_use_cases_layer() {
    for layer in ["entities", "io"] {
        for file in files_in(layer) {
            let source = fs::read_to_string(&file).expect("source is readable");

            assert!(
                !source.contains("pub struct ") || !source.contains("Action "),
                "{} — Actions are application logic and belong in use_cases",
                file.display()
            );
        }
    }
}
