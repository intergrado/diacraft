//! The release workflow's `macos` job: a matrix of two, one job for each architecture, so that no machine compiles the programs of both Macs at once. Nothing here runs a
//! workflow; these are the names the job holds. What each job does with its downloads and its bundle is `site/downloads.rs`'s.

use std::collections::BTreeSet;

use crate::site::deploy_site::{RELEASE, header, step, steps, value};

/// The architectures of the job's matrix, as (`arch`, `target`), in the order they are written.
fn matrix() -> Vec<(String, String)> {
    let header = header(RELEASE, "macos");
    let mut entries: Vec<(String, String)> = Vec::new();
    for line in header.split("include:").nth(1).unwrap_or_default().lines().map(str::trim) {
        if let Some(arch) = line.strip_prefix("- arch: ") {
            entries.push((arch.to_owned(), String::new()));
        } else if let (Some(target), Some(entry)) = (line.strip_prefix("target: "), entries.last_mut()) {
            entry.1 = target.to_owned();
        }
    }
    entries
}

#[test]
fn the_macos_job_is_a_matrix_of_the_two_architectures_and_one_that_fails_does_not_stop_the_other() {
    let header = header(RELEASE, "macos");
    let wanted = [("arm64", "aarch64-apple-darwin"), ("x86_64", "x86_64-apple-darwin")].map(|(a, t)| (a.to_owned(), t.to_owned()));
    assert_eq!(matrix(), wanted, "the two architectures and no other:\n{header}");
    assert!(header.contains("\n      fail-fast: false\n"), "one architecture failing does not stop the other:\n{header}");
    assert_eq!(value(&header, "name"), "macOS (${{ matrix.arch }})", "the job's name says its architecture");
    assert_eq!(value(&header, "runs-on"), "macos-26", "both on Apple silicon: the Intel programs are a cross build");
    assert_eq!(value(&header, "timeout-minutes"), "120");
    assert_eq!(value(&header, "TARGET"), "${{ matrix.target }}");
    assert_eq!(value(&header, "FILE_ARCH"), "${{ matrix.arch }}");
}

#[test]
fn each_macos_job_installs_its_own_target_and_builds_it_in_one_cargo_call() {
    let all: String = steps(RELEASE, "macos").into_iter().map(|(_, text)| text).collect();
    let cargo: Vec<&str> = all.lines().map(str::trim).filter(|line| line.contains("cargo ")).collect();
    assert!(cargo.iter().all(|line| line.matches("--target ").count() < 2), "a cargo call names two targets: {cargo:?}");
    assert_eq!(cargo, ["run: cargo build --release --locked --target \"$TARGET\" -p diacraft -p diacraft-cli"]);
    assert!(all.contains("--no-self-update --target \"$TARGET\"\n"), "the job installs its own target and no other:\n{all}");
    assert!(!all.contains("-apple-darwin"), "a step names a target of its own, where the job's is the matrix's:\n{all}");
}

#[test]
fn the_artifact_of_each_macos_job_holds_its_architecture_in_its_name() {
    let keep = step(RELEASE, "macos", "Keep the packages as an artifact");
    let name = value(keep.split("with:").nth(1).unwrap_or_default(), "name");
    assert_eq!(name, "diacraft-${{ needs.plan.outputs.name }}-macos-${{ matrix.arch }}", "two jobs cannot write one artifact");
}

#[test]
fn the_two_macos_jobs_together_upload_exactly_the_mac_files_the_checksums_job_lists() {
    let upload = step(RELEASE, "macos", "Upload to the draft release");
    let mut uploaded: Vec<String> = Vec::new();
    for (arch, _) in matrix() {
        let files = upload.split('"').filter_map(|word| word.strip_prefix("dist/"));
        uploaded.extend(files.map(|file| file.replace("$FILE_ARCH", &arch)));
    }
    let sums: String = steps(RELEASE, "checksums").into_iter().map(|(_, text)| text).collect();
    let list = sums.split("expected=$(printf").nth(1).and_then(|rest| rest.split("| sort").next()).expect("the checksums job's list");
    let listed: BTreeSet<&str> = list.split('"').filter(|word| word.starts_with("diacraft") && word.contains("-macos-")).collect();
    assert_eq!(listed.len(), 6, "a disk image, a zip and a bundle for each Mac: {listed:?}");
    assert_eq!(uploaded.iter().map(String::as_str).collect::<BTreeSet<_>>(), listed, "the files of the two jobs, taken together");
    assert_eq!(uploaded.len(), listed.len(), "no file is uploaded by both jobs: {uploaded:?}");
}
