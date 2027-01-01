//! The words of `diacraft --help`, as a table. `diacraft_usage` lays them out.

// i18n: Never translate the names of options (--out), of commands and of variables, file types (.vsdx), numbers, or words in backticks.
use diacraft_i18n::n_;
use diacraft_usage::{Entry, Look, blank, english, heading, para, render, row, usage, variable};

/// The page, in the order it is printed.
#[rustfmt::skip]
pub const PAGE: &[Entry] = &[
    usage("usage", n_!("Usage:"), "diacraft [options] [FILE]"),
    blank(),
    para("about", 0, n_!("Opens the DiaCraft window, on FILE (a .vsdx or another drawing file) if one is named, else on an empty drawing.\n\
        If a window of DiaCraft is open already, FILE opens there in a tab of its own.")),
    blank(),
    heading("options", n_!("Options:")),
    row("options.control", 2, "--control <port>", 21, n_!("Start the control server on 127.0.0.1:<port>, a port from 1 to 65535\n\
        (or DIACRAFT_CONTROL_PORT). Examples use 7997. The port has no password:\n\
        use it only while you drive the app, on a machine you trust.")),
    row("options.automation-read-root", 2, "--automation-read-root <folder>", 21, n_!("Keep the files the control channel reads (a drawing, a stencil, a template or a\n\
        picture that a request names) to this folder and the folders in it. Give it again\n\
        for more folders. Needs --control. Links and .. are followed before the check, and\n\
        a refusal says so in words. The window's own Open dialog is not kept to it.")),
    row("options.automation-write-root", 2, "--automation-write-root <folder>", 21, n_!("The same for the files the control channel writes (a save, an export, a print, a\n\
        screenshot). A kind with no folder grants no access of its kind: give both, or\n\
        give / (and a drive's root on Windows) to keep no limit. With neither flag the\n\
        channel may reach any path you can.")),
    row("options.automation-open-links", 2, "--automation-open-links", 21, n_!("Let window.followLink, on the control channel, open a web or mail address of a\n\
        link of the drawing (and FTP). Needs --control. Without it the command answers\n\
        the address and opens nothing. A click that a program sends never opens an\n\
        address, with or without it. No command and no settings file turns it on.")),
    row("options.lang", 2, "--lang <code>", 21, n_!("Show the window in this language for this start: auto (the system's preferred\n\
        languages) or a code that Options > Language lists, such as en or de (or\n\
        DIACRAFT_LANG). A region after it sets the numbers: en-DE. It is not saved")),
    row("options.new-window", 2, "--new-window", 21, n_!("Open a window of its own, even if one is open that would take FILE. A start with\n\
        --control, --lang or --reset-graphics, or with settings of its own\n\
        (DIACRAFT_CONFIG_DIR, DIACRAFT_NO_PREFS, a file named portable), does so without it")),
    row("options.reset-graphics", 2, "--reset-graphics", 21, n_!("Start after forgetting the graphics adapters that earlier starts left out. When a\n\
        start ends (a driver crashes or blocks) while DiaCraft tests an adapter, the next\n\
        start leaves that adapter out, and says so in the log; this tests it again")),
    row("options.version", 2, "--version", 21, n_!("Print the version and exit")),
    row("options.help", 2, "-h, --help", 21, n_!("Print this help and exit")),
    row("options.end", 2, "--", 21, n_!("What follows is the file, even if its name begins with a dash (--help too)")),
    blank(),
    heading("environment", n_!("Environment:")),
    variable("environment.control-port", 2, "DIACRAFT_CONTROL_PORT", 26, n_!("The port of --control, when the flag is not given")),
    variable("environment.lang", 2, "DIACRAFT_LANG", 26, n_!("The language of --lang, when the flag is not given")),
    variable("environment.i18n-dir", 2, "DIACRAFT_I18N_DIR", 26, n_!("A folder of translation catalogs (<code>/diacraft.tsv and, for a language with\n\
        translated Help, <code>/help/<topic id>.tsv) read at start, whose rows replace\n\
        the built-in ones: to see a correction before it is built in. What is wrong\n\
        with a catalog goes to the log")),
    variable("environment.automation-roots", 2, "DIACRAFT_AUTOMATION_READ_ROOT, DIACRAFT_AUTOMATION_WRITE_ROOT", 26, n_!("The folders of the two flags above, a list written as PATH is (: between\n\
        folders, ; on Windows), for the kind that has no flag. Used only with --control")),
    variable("environment.no-prefs", 2, "DIACRAFT_NO_PREFS", 26, n_!("Set it (to anything, empty too) to read and write no settings (config.toml, the\n\
        dictionaries) and keep no log file; log to standard error only. The run keeps\n\
        what it changes in memory until it ends")),
    variable("environment.config-dir", 2, "DIACRAFT_CONFIG_DIR", 26, n_!("The folder of the settings and of the log, in place of the platform's\n\
        (~/.config/diacraft on Linux, ~/Library/Application Support/diacraft\n\
        on macOS, %APPDATA%\\diacraft on Windows); with it unset, a file named\n\
        portable next to the program keeps them in config beside it instead. Set but\n\
        empty, it does what DIACRAFT_NO_PREFS does. A settings file that is broken, too\n\
        big, from a newer build or not writable is said once in the status bar, and the\n\
        app goes on")),
    variable("environment.no-splash", 2, "DIACRAFT_NO_SPLASH", 26, n_!("Set it to start without the splash popup (the octopus, the version, the\n\
        git release and the license); About DiaCraft in the File view shows it")),
    variable("environment.no-error-box", 2, "DIACRAFT_NO_ERROR_BOX", 26, n_!("Set it (to anything) to never open the message box that says DiaCraft could\n\
        not start (no graphics adapter can show the window, say): the failure goes\n\
        to the log and standard error, and the exit code is 1. A start with\n\
        --control opens none either, and neither does one run from a terminal")),
    variable("environment.wgpu-backend", 2, "WGPU_BACKEND", 26, n_!("Which graphics DiaCraft draws with: dx12, vulkan, gl (or metal on a Mac), or\n\
        a list with commas. Left unset, DiaCraft picks (DirectX 12 before Vulkan\n\
        on Windows), and falls back to the others when the first does not work.\n\
        Set, it is the only one tried")),
    variable("environment.gpu-probe-fail", 2, "DIACRAFT_GPU_PROBE_FAIL", 26, n_!("A diagnostic, for trying the defenses against a graphics driver that\n\
        crashes or blocks while DiaCraft tests it: <part of an adapter's name>:abort\n\
        or :hang makes the test of that adapter end the process, or block (the start\n\
        gives up after 12 s and leaves it out). The part is looked for, in any case,\n\
        in the adapter as the log writes it, e.g. UHD:abort, or Intel(R) UHD\n\
        Graphics (dx12):hang. Start again to see the adapter left out, and use\n\
        --reset-graphics to test it again. Leave it unset otherwise")),
];

/// The page as it is written, with no paint: what `diacraft --help` prints.
pub fn plain() -> String {
    render(PAGE, Look::default(), english)
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/args/usage/tests.rs"]
mod tests;
