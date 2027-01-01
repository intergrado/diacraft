//! The AppImage (`packaging/linux/make-appimage.sh`): what it puts in the AppDir, what it asks `appimagetool` for, and what it refuses. The tool is a stand-in here, a
//! script that writes down how it was run and what it was given, so that nothing is downloaded and nothing needs FUSE; the real tool and a real AppImage are for the
//! release workflow.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use crate::TempDir;
use crate::ci::packaging::{elf, names, programs, say, stencil_files};

/// A stand-in for `appimagetool`: it writes its environment's ARCH and VERSION and its arguments to `record`, lists the AppDir it was given, and writes the file it was
/// asked for. Two things it does as the real one does: it goes back to `OWD` (the folder a mounted AppImage was started from) when that is set, and with update
/// information it writes the `.zsync` file in the folder it is in, as `zsyncmake` does when it is given no `-o`. A file `no-zsyncmake` beside it stands for a tool
/// that has no `zsyncmake`: it says so and goes on, so the run still succeeds.
const FAKE_TOOL: &str = r#"#!/bin/sh
if [ -n "${OWD:-}" ]; then cd "$OWD" || exit 1; fi
appdir=""
last=""
previous=""
update=""
for argument in "$@"; do
    case $previous in --updateinformation | -u) update=$argument ;; esac
    previous=$argument
    appdir=$last
    last=$argument
done
{
    echo "ARCH=$ARCH"
    echo "VERSION=$VERSION"
    echo "ARGS=$*"
    echo "UPDATE=$update"
    (cd "$appdir" && find . | sort)
} >"$(dirname "$0")/record"
echo "an AppImage" >"$last"
if [ -n "$update" ] && [ ! -e "$(dirname "$0")/no-zsyncmake" ]; then
    echo "a zsync file" >"$(basename "$last").zsync"
fi
"#;

/// The script started on the two programs of `dir`, with no update information unless the caller sets `DIACRAFT_REPOSITORY`.
fn command(dir: &TempDir, name: &str, tool: Option<&Path>, runtime: Option<&Path>) -> Command {
    let mut command = Command::new("bash");
    command
        .env("PATH", crate::script_path())
        .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
        .env("DIACRAFT_LANGUAGE_PACKS_TABLE", dir.path().join("index").join("language-packs.txt"))
        .env_remove("APPIMAGETOOL")
        .env_remove("APPIMAGE_RUNTIME")
        .env_remove("DIACRAFT_REPOSITORY")
        .env_remove("OWD")
        .arg(xtask::root().join("packaging/linux/make-appimage.sh"))
        .arg(name)
        .arg(dir.path().join("out"))
        .arg(dir.path().join("bin"));
    if let Some(tool) = tool {
        command.env("APPIMAGETOOL", tool);
    }
    if let Some(runtime) = runtime {
        command.env("APPIMAGE_RUNTIME", runtime);
    }
    command
}

fn run(dir: &TempDir, name: &str, tool: Option<&Path>, runtime: Option<&Path>) -> Output {
    command(dir, name, tool, runtime).output().unwrap()
}

/// A scratch folder with the stand-in tool and a runtime file, and the two programs of CPU `machine`.
fn setup(machine: u8) -> (TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = TempDir::new("make-appimage");
    programs(&dir, &elf(machine), &elf(machine), "");
    dir.write("tools/appimagetool", FAKE_TOOL);
    std::fs::set_permissions(dir.path().join("tools/appimagetool"), std::fs::Permissions::from_mode(0o755)).unwrap();
    dir.write("tools/runtime", "a runtime");
    let tool = dir.path().join("tools/appimagetool");
    let runtime = dir.path().join("tools/runtime");
    (dir, tool, runtime)
}

#[test]
fn an_appimage_is_made_for_the_cpu_of_its_programs_with_the_runtime_it_was_given() {
    // The ARM build is aarch64 in the file's name as well as for the tool.
    for (machine, arch, tool_arch) in [(0x3e, "x86_64", "x86_64"), (0xb7, "arm64", "aarch64")] {
        let (dir, tool, runtime) = setup(machine);
        let out = run(&dir, "0.2.0", Some(&tool), Some(&runtime));
        assert!(out.status.success(), "{arch}: {}", say(&out));
        let file = format!("diacraft-0.2.0-linux-{tool_arch}.AppImage");
        assert_eq!(names(&dir.path().join("out")), [file.as_str()]);
        assert!(String::from_utf8_lossy(&out.stdout).trim_end().ends_with(&file), "the last line is the file: {}", say(&out));
        let record = std::fs::read_to_string(dir.path().join("tools/record")).unwrap();
        assert!(record.contains(&format!("ARCH={tool_arch}\n")), "{arch}: {record}");
        assert!(record.contains("VERSION=0.2.0\n"), "{record}");
        assert!(record.contains("--appimage-extract-and-run"), "the tool is an AppImage, and the runner has no FUSE: {record}");
        assert!(
            record.contains(&format!("--runtime-file {}", runtime.display())),
            "the runtime is the pinned one, not one the tool fetches: {record}"
        );
        assert!(std::fs::metadata(dir.path().join("out").join(&file)).unwrap().permissions().mode() & 0o111 != 0, "the file can be run");
    }
}

/// The name of a file is `diacraft-<version>-...` with no `v`: the workflow gives the version, and a tag given all the same is named as its version.
#[test]
fn the_v_of_a_tag_is_in_no_file_name_and_a_label_is_kept() {
    for (name, said) in [("v0.2.1", "0.2.1"), ("v0.3.0-rc.1", "0.3.0-rc.1"), ("dev-1a2b3c4", "dev-1a2b3c4")] {
        let (dir, tool, runtime) = setup(0xb7);
        let out = run(&dir, name, Some(&tool), Some(&runtime));
        assert!(out.status.success(), "{name}: {}", say(&out));
        assert_eq!(names(&dir.path().join("out")), [format!("diacraft-{said}-linux-aarch64.AppImage")], "{name}");
    }
}

#[test]
fn the_appdir_holds_both_programs_the_entry_the_icon_the_licences_and_an_apprun_that_can_start_the_command_line() {
    let (dir, tool, runtime) = setup(0x3e);
    let out = run(&dir, "0.2.0", Some(&tool), Some(&runtime));
    assert!(out.status.success(), "{}", say(&out));
    let record = std::fs::read_to_string(dir.path().join("tools/record")).unwrap();
    crate::ci::packaging::assert_document_files(&record.lines().collect::<Vec<_>>(), "./usr/share");
    for path in [
        "./AppRun",
        "./app.diacraft.desktop",
        "./app.diacraft.png",
        "./.DirIcon",
        "./usr/bin/diacraft",
        "./usr/bin/diacraft-cli",
        "./usr/share/applications/app.diacraft.desktop",
        "./usr/share/icons/hicolor/256x256/apps/app.diacraft.png",
        "./usr/share/doc/diacraft/LICENSE-MIT",
        "./usr/share/doc/diacraft/LICENSE-APACHE",
        "./usr/share/doc/diacraft/NOTICE",
        "./usr/share/doc/diacraft/ATTRIBUTION.md",
        "./usr/share/doc/diacraft/THIRD-PARTY-LICENSES.txt",
    ] {
        assert!(record.lines().any(|l| l == path), "{path} is not in the AppDir: {record}");
    }
    // AppRun is a script of its own: run with a stand-in for each program, it starts the window program, the command line for --cli, and the command line for a name.
    let apprun = dir.path().join("apprun");
    std::fs::create_dir_all(apprun.join("usr/bin")).unwrap();
    for program in ["diacraft", "diacraft-cli"] {
        std::fs::write(apprun.join("usr/bin").join(program), format!("#!/bin/sh\necho {program} \"$@\"\n")).unwrap();
        std::fs::set_permissions(apprun.join("usr/bin").join(program), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // The script is the one the packaging script writes: read from the script itself.
    let source = std::fs::read_to_string(xtask::root().join("packaging/linux/make-appimage.sh")).unwrap();
    let script = source.split("<<'APPRUN'\n").nth(1).and_then(|rest| rest.split("\nAPPRUN\n").next()).expect("AppRun is in the script");
    std::fs::write(apprun.join("AppRun"), format!("{script}\n")).unwrap();
    std::fs::set_permissions(apprun.join("AppRun"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let start = |argv0: Option<&str>, args: &[&str]| {
        let mut command = Command::new(apprun.join("AppRun"));
        command.args(args).env_remove("ARGV0");
        if let Some(argv0) = argv0 {
            command.env("ARGV0", argv0);
        }
        String::from_utf8(command.output().unwrap().stdout).unwrap()
    };
    assert_eq!(start(None, &["a.diacraft"]), "diacraft a.diacraft\n");
    assert_eq!(start(Some("./DiaCraft.AppImage"), &["--version"]), "diacraft --version\n");
    assert_eq!(start(Some("./x.AppImage"), &["--cli", "--version"]), "diacraft-cli --version\n");
    assert_eq!(start(Some("diacraft-cli"), &["convert", "a"]), "diacraft-cli convert a\n");
    assert_eq!(start(Some("/usr/local/bin/diacraft-cli"), &["--version"]), "diacraft-cli --version\n");
    assert_eq!(start(Some("not-diacraft-cli-at-all"), &["--version"]), "diacraft --version\n", "only the name diacraft-cli starts the command line");
}

#[test]
fn an_appimage_needs_the_tool_and_the_runtime_that_the_workflow_checked() {
    let (dir, tool, runtime) = setup(0x3e);
    for (given_tool, given_runtime, said) in [
        (None, Some(&runtime), "APPIMAGETOOL must be the path of appimagetool"),
        (Some(&tool), None, "APPIMAGE_RUNTIME must be the path of the type 2 runtime"),
        (Some(&dir.path().join("tools/missing")), Some(&runtime), "APPIMAGETOOL must be the path of appimagetool"),
    ] {
        let out = run(&dir, "0.2.0", given_tool.map(|p| p.as_path()), given_runtime.map(|p| p.as_path()));
        assert!(!out.status.success(), "{}", say(&out));
        assert!(say(&out).contains(said), "{}", say(&out));
    }
    assert!(!dir.path().join("out").join("diacraft-0.2.0-linux-x86_64.AppImage").exists());
}

#[test]
fn programs_of_two_kinds_are_not_one_appimage() {
    let (dir, tool, runtime) = setup(0x3e);
    dir.write_bytes("bin/diacraft-cli", &elf(0xb7));
    let out = run(&dir, "0.2.0", Some(&tool), Some(&runtime));
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("one download holds one architecture"), "{}", say(&out));
}

/// The two tools the workflow downloads to make an AppImage are pinned by version and by the checksum of each CPU's file (the rule for a tool downloaded in a workflow, as
/// `site` and `ci.yml` do for theirs), and never taken from a rolling release.
#[test]
fn the_workflow_pins_the_appimage_tool_and_runtime_by_version_and_by_a_checksum_for_each_cpu() {
    let workflow = std::fs::read_to_string(xtask::root().join(".github/workflows/release.yml")).unwrap();
    for key in ["appimagetool_sha256", "appimage_runtime_sha256"] {
        let sums: Vec<&str> = workflow.lines().map(str::trim).filter_map(|l| l.strip_prefix(&format!("{key}: "))).collect();
        assert_eq!(sums.len(), 2, "{key}: one for each CPU of the Linux job: {sums:?}");
        for sum in &sums {
            assert!(sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()), "{key} is `{sum}`");
        }
        assert_ne!(sums[0], sums[1], "{key}: the two CPUs have two files");
    }
    let value = |name: &str| {
        let prefix = format!("{name}: ");
        workflow
            .lines()
            .map(str::trim)
            .find_map(|l| l.strip_prefix(&prefix))
            .unwrap_or_else(|| panic!("release.yml has no `{name}:` line"))
            .trim_matches('"')
            .to_owned()
    };
    let tool = value("APPIMAGETOOL_VERSION");
    assert!(
        tool.split('.').count() == 3 && tool.split('.').all(|n| n.bytes().all(|b| b.is_ascii_digit()) && !n.is_empty()),
        "a numbered release of the tool: {tool}"
    );
    let runtime = value("APPIMAGE_RUNTIME_VERSION");
    assert!(runtime.len() == 8 && runtime.bytes().all(|b| b.is_ascii_digit()), "a dated release of the runtime: {runtime}");
    assert!(!workflow.contains("download/continuous"), "a rolling release is not a version");
    assert!(workflow.contains("sha256sum --check --strict"), "each download is checked");
}

/// The tool and the runtime may be given by paths relative to where the script is started, as the workflows give the folders of the programs; they are made absolute
/// before the tool is run, which is an AppImage that unpacks itself and runs from a folder of its own.
#[test]
fn the_tool_and_the_runtime_given_by_relative_paths_are_passed_on_as_absolute_ones() {
    let (dir, _, _) = setup(0x3e);
    let out = Command::new("bash")
        .current_dir(dir.path())
        .env("PATH", crate::script_path())
        .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
        .env("DIACRAFT_LANGUAGE_PACKS_TABLE", dir.path().join("index").join("language-packs.txt"))
        .env("APPIMAGETOOL", "tools/appimagetool")
        .env("APPIMAGE_RUNTIME", "tools/runtime")
        .env_remove("DIACRAFT_REPOSITORY")
        .env_remove("OWD")
        .arg(xtask::root().join("packaging/linux/make-appimage.sh"))
        .args(["0.2.0", "out", "bin"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", say(&out));
    let record = std::fs::read_to_string(dir.path().join("tools/record")).unwrap();
    let runtime = dir.path().join("tools/runtime");
    assert!(record.contains(&format!("--runtime-file {}", runtime.display())), "the runtime is an absolute path: {record}");
    assert!(dir.path().join("out/diacraft-0.2.0-linux-x86_64.AppImage").is_file());
}

/// The stencil files go in `usr/share/diacraft/stencils/` of the AppDir: the AppImage mounts it, `AppRun` starts `usr/bin/diacraft`, and the program finds `../share/diacraft/stencils`
/// beside its own folder (the third folder). Files that are not the build's are no AppImage.
#[test]
fn the_appdir_holds_the_stencil_files_beside_the_programs_share_folder() {
    let (dir, tool, runtime) = setup(0x3e);
    let out = run(&dir, "0.2.0", Some(&tool), Some(&runtime));
    assert!(out.status.success(), "{}", say(&out));
    let record = std::fs::read_to_string(dir.path().join("tools/record")).unwrap();
    for (name, _) in stencil_files() {
        let path = format!("./usr/share/diacraft/stencils/{name}");
        assert!(record.lines().any(|l| l == path), "{path} is not in the AppDir: {record}");
    }
    let (dir, tool, runtime) = setup(0x3e);
    std::fs::write(dir.path().join("bin/stencils").join(&stencil_files()[0].0), b"changed").unwrap();
    let out = run(&dir, "0.2.0", Some(&tool), Some(&runtime));
    assert!(!out.status.success() && say(&out).contains("another size or SHA-256 than the index says"), "{}", say(&out));
    assert!(!dir.path().join("out").exists() || names(&dir.path().join("out")).is_empty(), "no AppImage is written");
}

/// The update information of the AppImage of `cpu` (the CPU of a file name), released from the repository `intergrado/diacraft`: the latest release of GitHub, and the
/// `.zsync` file of this CPU whatever its version is (the form `gh-releases-zsync` of the AppImage specification).
fn update_information(cpu: &str) -> String {
    format!("gh-releases-zsync|intergrado|diacraft|latest|diacraft-*-linux-{cpu}.AppImage.zsync")
}

#[test]
fn an_appimage_built_for_a_repository_says_where_its_updates_are_and_has_the_zsync_file_beside_it() {
    for (machine, cpu) in [(0x3e, "x86_64"), (0xb7, "aarch64")] {
        let (dir, tool, runtime) = setup(machine);
        let out = command(&dir, "0.3.1", Some(&tool), Some(&runtime)).env("DIACRAFT_REPOSITORY", "intergrado/diacraft").output().unwrap();
        assert!(out.status.success(), "{cpu}: {}", say(&out));
        let file = format!("diacraft-0.3.1-linux-{cpu}.AppImage");
        let record = std::fs::read_to_string(dir.path().join("tools/record")).unwrap();
        let said = update_information(cpu);
        assert!(record.contains(&format!("UPDATE={said}\n")), "{cpu}: the tool is given the update information: {record}");
        assert_eq!(names(&dir.path().join("out")), [file.clone(), format!("{file}.zsync")], "{cpu}: both files of the release are in OUT_DIR");
        assert!(String::from_utf8_lossy(&out.stdout).trim_end().ends_with(&file), "the last line is still the AppImage: {}", say(&out));
    }
}

/// `appimagetool` runs `zsyncmake` in its own folder, and goes back to `OWD` when a mounted AppImage set it: neither is where the release's files are.
#[test]
fn the_zsync_file_is_in_out_dir_whatever_the_folder_the_script_is_started_from_and_whatever_owd_says() {
    let (dir, tool, runtime) = setup(0x3e);
    std::fs::create_dir_all(dir.path().join("elsewhere")).unwrap();
    let out = command(&dir, "0.3.1", Some(&tool), Some(&runtime))
        .current_dir(dir.path())
        .env("DIACRAFT_REPOSITORY", "intergrado/diacraft")
        .env("OWD", dir.path().join("elsewhere"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", say(&out));
    let zsync = "diacraft-0.3.1-linux-x86_64.AppImage.zsync";
    assert!(dir.path().join("out").join(zsync).is_file(), "the .zsync is beside the AppImage");
    assert!(!dir.path().join(zsync).exists(), "not in the folder the script was started from");
    assert!(!dir.path().join("elsewhere").join(zsync).exists(), "not in OWD");
}

/// `appimagetool` only warns when it has no `zsyncmake`, and writes a file with update information and no `.zsync` to go with it: an update of it would fail for everyone.
#[test]
fn an_appimage_whose_zsync_file_was_not_written_is_refused() {
    let (dir, tool, runtime) = setup(0x3e);
    dir.write("tools/no-zsyncmake", "");
    let out = command(&dir, "0.3.1", Some(&tool), Some(&runtime)).env("DIACRAFT_REPOSITORY", "intergrado/diacraft").output().unwrap();
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("the .zsync file was not written"), "{}", say(&out));
}

/// A build that names no repository (a build by hand) has nowhere to take updates from. A `.zsync` of an earlier run is not left to pass for this one.
#[test]
fn an_appimage_built_for_no_repository_has_no_update_information_and_no_zsync_file() {
    let (dir, tool, runtime) = setup(0x3e);
    dir.write("out/diacraft-0.3.1-linux-x86_64.AppImage.zsync", "of an earlier run");
    let out = run(&dir, "0.3.1", Some(&tool), Some(&runtime));
    assert!(out.status.success(), "{}", say(&out));
    let record = std::fs::read_to_string(dir.path().join("tools/record")).unwrap();
    assert!(record.contains("UPDATE=\n"), "no update information: {record}");
    assert_eq!(names(&dir.path().join("out")), ["diacraft-0.3.1-linux-x86_64.AppImage"]);
}

/// `appimagetool` is run from `OUT_DIR`, so the folder the AppDir is staged in is made absolute first: a relative `TMPDIR` is as good as an absolute one.
#[test]
fn a_relative_tmpdir_is_as_good_as_an_absolute_one() {
    let (dir, tool, runtime) = setup(0x3e);
    std::fs::create_dir_all(dir.path().join("tmp")).unwrap();
    let out = command(&dir, "0.3.1", Some(&tool), Some(&runtime))
        .current_dir(dir.path())
        .env("TMPDIR", "tmp")
        .env("DIACRAFT_REPOSITORY", "intergrado/diacraft")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", say(&out));
    assert!(dir.path().join("out/diacraft-0.3.1-linux-x86_64.AppImage.zsync").is_file());
}

#[test]
fn a_repository_that_is_not_owner_and_name_stops_the_script() {
    for bad in ["diacraft", "intergrado/diacraft/x", "intergrado|diacraft", "/diacraft", "intergrado/"] {
        let (dir, tool, runtime) = setup(0x3e);
        let out = command(&dir, "0.3.1", Some(&tool), Some(&runtime)).env("DIACRAFT_REPOSITORY", bad).output().unwrap();
        assert!(!out.status.success(), "{bad}: {}", say(&out));
        assert!(say(&out).contains("DIACRAFT_REPOSITORY must be owner/name"), "{bad}: {}", say(&out));
    }
}

/// The `.zsync` files are files of the release: the Linux job uploads them beside the AppImages, and the last job holds the release to its list, which names them. The
/// names are the ones the update information asks for, so a release whose AppImage asks for a file it does not hold never becomes a draft with checksums.
#[test]
fn the_workflow_uploads_the_zsync_files_the_update_information_names_and_holds_the_release_to_them() {
    let workflow = std::fs::read_to_string(xtask::root().join(".github/workflows/release.yml")).unwrap();
    let linux = workflow.split("\n  linux:\n").nth(1).and_then(|rest| rest.split("\n  windows:\n").next()).expect("the linux job");
    let upload = linux.split("gh release upload").nth(1).expect("the linux job uploads");
    for file in ["AppImage", "AppImage.zsync"] {
        let said = format!("\"dist/diacraft-$VERSION-linux-$FILE_ARCH.{file}\"");
        assert!(upload.contains(&said), "the linux job does not upload {said}: {upload}");
    }
    let list = workflow.split("expected=$(printf").nth(1).and_then(|rest| rest.split("| sort").next()).expect("the checksums job's list");
    let listed: Vec<&str> = list.split('"').filter(|word| word.ends_with(".zsync")).collect();
    let mut wanted = Vec::new();
    for cpu in ["x86_64", "aarch64"] {
        let pattern = update_information(cpu);
        let (before, after) = pattern.rsplit('|').next().unwrap().split_once('*').expect("the version is a wildcard");
        wanted.push(format!("{before}$VERSION{after}"));
    }
    assert_eq!(listed, wanted, "the .zsync files of the release, one for each CPU, under the names the update information asks for");
}

/// Before anything is uploaded the job reads back what is in the file it made: the update information the runtime prints, and the `.zsync` file that names it.
#[test]
fn the_workflow_reads_the_update_information_back_from_the_appimage_before_it_uploads() {
    let workflow = std::fs::read_to_string(xtask::root().join(".github/workflows/release.yml")).unwrap();
    let smoke = workflow
        .split("- name: Smoke test the AppImage")
        .nth(1)
        .and_then(|rest| rest.split("- name: ").next())
        .expect("the smoke test of the AppImage");
    assert!(smoke.contains("--appimage-updateinformation"), "the update information is read from the file: {smoke}");
    assert!(
        smoke.contains("gh-releases-zsync|${DIACRAFT_REPOSITORY%%/*}|${DIACRAFT_REPOSITORY#*/}|latest|diacraft-*-linux-$FILE_ARCH.AppImage.zsync"),
        "it is held to the string make-appimage.sh writes: {smoke}"
    );
    assert!(smoke.contains("$appimage.zsync"), "the .zsync file is checked: {smoke}");
}
