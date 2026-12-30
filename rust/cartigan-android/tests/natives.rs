//! Java and Rust only meet when the app runs, and a name that Rust has twice only stops the build for
//! Android. So both sides are compared here, by their source.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const PREFIX: &str = "Java_dev_thor_cartigan_Native_";

fn sources(folder: &Path, ending: &str, text: &mut String) {
    for entry in fs::read_dir(folder).expect("the sources are there") {
        let path = entry.expect("a file").path();
        if path.is_dir() {
            sources(&path, ending, text);
        } else if path.extension().is_some_and(|own| own == ending) {
            text.push_str(&fs::read_to_string(&path).expect("text"));
        }
    }
}

/// How often each name is there: whatever stands between `start` and the next bracket.
fn count(text: &str, start: impl Fn(&str) -> Option<&str>) -> BTreeMap<String, usize> {
    let mut names = BTreeMap::new();
    for line in text.lines() {
        if let Some((name, _)) = start(line).and_then(|rest| rest.split_once('(')) {
            *names.entry(name.trim().to_owned()).or_default() += 1;
        }
    }
    names
}

#[test]
fn every_native_name_is_there_once_on_both_sides() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (mut rust, mut java) = (String::new(), String::new());
    sources(&root.join("src"), "rs", &mut rust);
    sources(&root.join("java"), "java", &mut java);
    let rust = count(&rust, |line| {
        line.contains("extern \"system\" fn").then(|| line.split_once(PREFIX))?.map(|two| two.1)
    });
    // Java can have one name for two functions, but then Rust needs longer ones.
    let java = count(&java, |line| {
        let (before, after) = line.split_once(" native ")?;
        before.trim_start().starts_with("static").then_some(after)?.split_once(' ').map(|two| two.1)
    });
    assert!(java.len() > 80, "{java:?}");
    for (side, names) in [("Rust", &rust), ("Java", &java)] {
        let twice: Vec<_> = names.iter().filter(|(_, count)| **count > 1).collect();
        assert!(twice.is_empty(), "{side} has these more than once: {twice:?}");
    }
    let missing = |from: &BTreeMap<String, usize>, on: &BTreeMap<String, usize>| {
        from.keys().filter(|name| !on.contains_key(*name)).cloned().collect::<Vec<_>>()
    };
    assert_eq!(missing(&java, &rust), [""; 0], "Rust lacks these");
    assert_eq!(missing(&rust, &java), [""; 0], "Java lacks these");
}
