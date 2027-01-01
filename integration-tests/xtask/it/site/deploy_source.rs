//! The choice of the commit that the website's deploy by hand builds: `packaging/deploy-site-source.sh`, the script that the first job of `.github/workflows/deploy-site.yml`
//! runs. Each test runs that script against a small git repository made here.

use std::path::PathBuf;
use std::process::{Command, Output};

use super::deploy_site::say;
use crate::TempDir;

const SCRIPT: &str = "packaging/deploy-site-source.sh";

/// A repository with two commits on `main` (versions 1.2.3 and 1.2.4) and one commit beside it (2.0.0), each commit dated, with the tags a person may give the script.
struct Repo {
    dir: TempDir,
}

impl Repo {
    fn new() -> Repo {
        let repo = Repo { dir: TempDir::new("deploy-source") };
        std::fs::create_dir_all(repo.work()).unwrap();
        repo.git("2024-06-30", &["init", "-q", "-b", "main"]);
        repo.commit("2024-06-30", "1.2.3");
        for tag in ["v1.2.3", "v1.2.3-rc1", "v1.2.9"] {
            repo.git("2024-06-30", &["tag", tag]);
        }
        repo.git("2024-07-01", &["checkout", "-q", "-b", "side"]);
        repo.commit("2024-07-01", "2.0.0");
        repo.git("2024-07-01", &["tag", "v2.0.0"]);
        repo.git("2026-02-03", &["checkout", "-q", "main"]);
        repo.commit("2026-02-03", "1.2.4");
        // An annotated tag, which the release's own tags may be: the commit is the one it points at, not the tag object.
        repo.git("2026-02-03", &["tag", "-a", "-m", "release", "v1.2.4"]);
        repo
    }

    fn work(&self) -> PathBuf {
        self.dir.path().join("repo")
    }

    /// Runs `git` with no configuration of this machine, at a fixed date, and returns what it printed.
    fn git(&self, date: &str, args: &[&str]) -> String {
        let date = format!("{date}T12:00:00 +0000");
        let out = Command::new("git")
            .current_dir(self.work())
            .env("HOME", self.dir.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_DATE", &date)
            .env("GIT_COMMITTER_DATE", &date)
            .args(["-c", "user.name=Tester", "-c", "user.email=tester@example.invalid", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    fn commit(&self, date: &str, version: &str) {
        // A section before `[workspace.package]` that has a `version` of its own, which is not the one that counts.
        let manifest = format!(
            "[workspace]\nmembers = []\n\n[workspace.metadata.tool]\nversion = \"9.9.9\"\n\n[workspace.package]\nversion = \"{version}\"\nedition = \"2024\"\n"
        );
        std::fs::write(self.work().join("Cargo.toml"), manifest).unwrap();
        self.git(date, &["add", "Cargo.toml"]);
        self.git(date, &["commit", "-q", "-m", version]);
    }

    fn rev(&self, name: &str) -> String {
        self.git("2026-02-03", &["rev-parse", name])
    }

    /// The script as the workflow runs it: in the checkout, with the input in `TAG`, main's head in `GITHUB_SHA`; returns what it said and what it wrote for the next jobs.
    fn run(&self, tag: &str) -> (Output, String) {
        let output = self.dir.path().join("github_output");
        std::fs::write(&output, "").unwrap();
        let out = Command::new("bash")
            .arg(xtask::root().join(SCRIPT))
            .current_dir(self.work())
            .env_clear()
            .env("PATH", crate::script_path())
            .env("HOME", self.dir.path())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("TAG", tag)
            .env("GITHUB_SHA", self.rev("main"))
            .env("GITHUB_OUTPUT", &output)
            .output()
            .unwrap();
        (out, std::fs::read_to_string(&output).unwrap())
    }

    /// The script, which must accept the input: the three values it wrote.
    fn chosen(&self, tag: &str) -> (String, String, String) {
        let (out, written) = self.run(tag);
        assert!(out.status.success(), "{tag:?}: {}", say(&out));
        let value = |key: &str| {
            let prefix = format!("{key}=");
            written.lines().find_map(|l| l.strip_prefix(&prefix)).unwrap_or_else(|| panic!("{tag:?}: no {key} in {written:?}")).to_owned()
        };
        (value("commit"), value("name"), value("year"))
    }

    /// The script, which must refuse the input with words, and write nothing for the next jobs.
    fn refused(&self, tag: &str, words: &str) -> String {
        let (out, written) = self.run(tag);
        assert!(!out.status.success(), "{tag:?} is accepted: {}", say(&out));
        let said = say(&out);
        assert!(said.contains("::error::") && said.contains(words), "{tag:?}: the script must say `{words}`, it said: {said}");
        assert_eq!(written, "", "{tag:?}: a refused input leaves nothing for the next jobs");
        said
    }
}

#[test]
fn a_release_tag_on_main_is_built_from_its_commit_and_named_as_the_release_workflow_names_it() {
    let repo = Repo::new();
    let first = repo.rev("main~1");
    assert_eq!(repo.chosen("v1.2.3"), (first, "v1.2.3".to_owned(), "2024".to_owned()));
    assert_eq!(repo.chosen("v1.2.4"), (repo.rev("main"), "v1.2.4".to_owned(), "2026".to_owned()), "an annotated tag gives its commit");
}

#[test]
fn with_no_tag_the_head_of_main_is_built_and_named_for_its_commit() {
    let repo = Repo::new();
    let head = repo.rev("main");
    let name = format!("dev-{}", &head[..7]);
    assert_eq!(repo.chosen(""), (head, name, "2026".to_owned()));
}

#[test]
fn an_input_that_is_not_a_release_tag_is_refused_before_anything_uses_it() {
    let repo = Repo::new();
    let capital = "v1.2.3".to_uppercase();
    for bad in [
        "v1.2.3-rc1",
        "1.2.3",
        "v1.2",
        "v1.2.3.4",
        "v1.2.3 ",
        capital.as_str(),
        "main",
        "refs/tags/v1.2.3",
        "v1.2.3;touch pwned",
        "v1.2.3$(touch pwned)",
        "`touch pwned`",
        "v1.2.3\nv1.2.4",
        "v1.2.3\n::add-mask::secret",
    ] {
        let said = repo.refused(bad, "is not a release tag");
        assert!(!said.lines().any(|l| l.starts_with("::add-mask::")), "{bad:?}: the input writes a command of the runner into the log: {said}");
        assert!(!repo.work().join("pwned").exists(), "{bad:?}: the input ran as a command");
    }
}

#[test]
fn a_tag_that_is_not_there_is_not_on_main_or_says_another_version_than_cargo_toml_is_refused() {
    let repo = Repo::new();
    repo.refused("v9.9.9", "there is no tag v9.9.9");
    repo.refused("v2.0.0", "is not on main");
    repo.refused("v1.2.9", "Cargo.toml says version '1.2.3'");
}
