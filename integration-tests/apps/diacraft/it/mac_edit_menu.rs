//! The Edit menu of a file panel on a Mac, on the process's main thread (`harness = false`): the bar holds one menu before, two while a panel is up and one
//! again after, the same bar as before, also when what runs unwinds. Every read goes through safe calls. Elsewhere than on a Mac there is nothing to run.
#![forbid(unsafe_code)]

/// The name a test runner asks for and runs.
const NAME: &str = "mac_edit_menu";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--list") {
        list(&args);
    } else {
        run();
    }
}

/// What a test runner asks for before it runs anything: the one test, and none ignored, on a Mac.
fn list(args: &[String]) {
    if cfg!(target_os = "macos") && !args.iter().any(|arg| arg == "--ignored") {
        println!("{NAME}: test");
    }
}

#[cfg(target_os = "macos")]
fn run() {
    mac::run();
}

#[cfg(not(target_os = "macos"))]
fn run() {}

#[cfg(target_os = "macos")]
mod mac {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

    use diacraft_desktop::edit_menu::with_edit_menu;
    use objc2::rc::Retained;
    use objc2::{MainThreadMarker, sel};
    use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};

    fn fail(what: &str) -> ! {
        eprintln!("mac_edit_menu: {what}");
        std::process::exit(1);
    }

    fn check(holds: bool, what: &str) {
        if !holds {
            fail(what);
        }
    }

    fn items(menu: &NSMenu) -> Vec<Retained<NSMenuItem>> {
        (0..menu.numberOfItems()).filter_map(|at| menu.itemAtIndex(at)).collect()
    }

    /// The items of the Edit menu in the bar `main`, as AppKit holds them.
    fn edit_items(main: &NSMenu) -> Vec<Retained<NSMenuItem>> {
        let edit = main.itemAtIndex(1).and_then(|item| item.submenu()).unwrap_or_else(|| fail("no second menu"));
        items(&edit)
    }

    /// The menu starts with the system's six items, their keys and actions, and two lines. The system puts entries of its own under them (it does so in every menu named Edit),
    /// and none of those does what one of the six does.
    fn check_items(main: &NSMenu) {
        let items = edit_items(main);
        let command = NSEventModifierFlags::Command;
        let shift = command | NSEventModifierFlags::Shift;
        let wanted = [
            Some(("Undo", "z", command, sel!(undo:))),
            Some(("Redo", "z", shift, sel!(redo:))),
            None,
            Some(("Cut", "x", command, sel!(cut:))),
            Some(("Copy", "c", command, sel!(copy:))),
            Some(("Paste", "v", command, sel!(paste:))),
            None,
            Some(("Select All", "a", command, sel!(selectAll:))),
        ];
        let titles: Vec<String> = items.iter().map(|item| item.title().to_string()).collect();
        println!("mac_edit_menu: {}", titles.join(" | "));
        check(items.len() >= wanted.len(), &format!("{} entries: {}", items.len(), titles.join(" | ")));
        let ours = |item: &NSMenuItem| item.action().is_some_and(|action| wanted.iter().flatten().any(|(.., known)| *known == action));
        check(!items[wanted.len()..].iter().any(|item| ours(item)), &format!("an item twice: {}", titles.join(" | ")));
        for (item, wanted) in items.iter().zip(wanted) {
            match wanted {
                None => check(item.isSeparatorItem(), "a line"),
                Some((title, key, mask, action)) => {
                    check(item.title().to_string() == title, &format!("{title} reads {}", item.title()));
                    check(item.keyEquivalent().to_string().eq_ignore_ascii_case(key), &format!("{title} is on {key}"));
                    check(item.keyEquivalentModifierMask() == mask, &format!("{title}: the keys held"));
                    check(item.action() == Some(action), &format!("{title}: what it does"));
                }
            }
        }
    }

    pub(super) fn run() {
        let Some(mtm) = MainThreadMarker::new() else { fail("harness = false runs on the main thread") };
        let program = NSApplication::sharedApplication(mtm);
        program.finishLaunching();
        // A bar of one menu, as the window library makes.
        let own = NSMenu::new(mtm);
        own.addItem(&NSMenuItem::new(mtm));
        program.setMainMenu(Some(&own));
        let held = Retained::as_ptr(&own);
        let bar = || program.mainMenu().unwrap_or_else(|| fail("no main menu"));
        let one = |when: &str| {
            check(bar().numberOfItems() == 1, &format!("one menu {when}"));
            check(Retained::as_ptr(&bar()) == held, &format!("the bar of before {when}"));
        };

        let given = with_edit_menu(|| {
            check(bar().numberOfItems() == 2, "two menus while a panel is up");
            check(Retained::as_ptr(&bar()) == held, "in the bar that was there");
            check_items(&bar());
            "chosen"
        });
        check(given == "chosen", "what runs gives back what it gave");
        one("after");

        with_edit_menu(|| check(bar().numberOfItems() == 2, "a second panel has the menu too"));
        one("after the second");

        let unwound = catch_unwind(AssertUnwindSafe(|| {
            with_edit_menu(|| resume_unwind(Box::new("unwinding")));
        }));
        check(unwound.is_err(), "it unwound");
        one("after an unwinding panel");
        println!("mac_edit_menu: ok");
    }
}
