//! Tries what the cases rely on and none of them shows: which may be left out on another system, and that a link is one.

use crate::Folder;
use crate::odd::{LIST, NO_LINK, left_out};

#[test]
fn only_what_a_system_cannot_hold_is_left_out() {
    let errors: Vec<&str> = LIST.iter().map(|(_, _, reason)| reason.error).chain([NO_LINK, "No space left on device (os error 28)", ""]).collect();
    for (among, name, reason) in LIST {
        if let Some(system) = reason.systems.iter().find(|system| !["macos", "windows"].contains(system)) {
            panic!("no case may be left out on {system}, but the list says so of {name}");
        }
        for system in ["linux", "macos", "windows", "freebsd"] {
            for error in &errors {
                let right = (reason.systems.contains(&system) && *error == reason.error).then_some(reason.why);
                let error = format!("docs/a.md: {error}");
                if left_out(system, *among, name, &error) != right {
                    panic!("{name}, on {system} with the error {error:?}: the reason should be {right:?}");
                }
                if left_out(system, *among, "a case that isn't in the list", &error).is_some() {
                    panic!("on {system}, a case that isn't in the list is left out with the error {error:?}");
                }
            }
        }
    }
}

#[test]
fn a_link_has_to_be_one() {
    let f = Folder::new();
    let link = |switch: &str, path: &str| {
        f.git(&["config", "core.symlinks", switch])?;
        f.link(path, "docs/a.md")
    };
    f.git(&["init", "--quiet", "--template="]).expect("Git starts a repository");
    if !link("false", "file").is_err_and(|e| e.contains(NO_LINK)) {
        panic!("a plain file passes for a link");
    }
    link("true", "link").expect("Git makes a link");
    if f.leads_to("link", "docs/b.md").is_ok() {
        panic!("a link passes that leads elsewhere");
    }
}
