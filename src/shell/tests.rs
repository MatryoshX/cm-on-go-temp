use super::*;
use crate::vault::test_support::scratch_dir;

fn path(text: &str) -> Option<PathBuf> {
    Some(PathBuf::from(text))
}

#[test]
fn brave_is_tried_before_edge() {
    let found = browser_candidates(path("pf"), path("pf86"), path("local"));
    // The file names are compared as text: the constants use Windows separators.
    let programs: Vec<&str> = found
        .iter()
        .map(|p| {
            let text = p.to_str().unwrap();
            if text.ends_with("msedge.exe") {
                "edge"
            } else if text.ends_with("brave.exe") {
                "brave"
            } else {
                "other"
            }
        })
        .collect();
    assert_eq!(programs, ["brave", "brave", "brave", "edge", "edge"]);
    assert!(found[0].starts_with("pf"));
    assert!(found[2].starts_with("local"));
    assert!(found[3].starts_with("pf86"));
    assert!(found[4].starts_with("pf"));
}

#[test]
fn missing_folders_are_skipped() {
    assert!(browser_candidates(None, None, None).is_empty());
    let found = browser_candidates(None, None, path("local"));
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("local"));
}

#[test]
fn the_window_is_an_app_mode_window_without_a_profile_by_default() {
    let args = app_args("http://127.0.0.1:1/#abc", None);
    assert_eq!(args, [OsString::from("--app=http://127.0.0.1:1/#abc")]);
}

#[test]
fn a_clean_profile_points_the_browser_at_its_own_folder() {
    let args = app_args("http://127.0.0.1:1/", Some(Path::new("tmp-profile")));
    assert_eq!(args[1], OsString::from("--user-data-dir=tmp-profile"));
    assert!(args.contains(&OsString::from("--no-first-run")));
    assert!(args.contains(&OsString::from("--disable-sync")));
    assert!(args.contains(&OsString::from("--disable-extensions")));
}

#[test]
fn the_profile_folder_is_removed_when_the_window_is_dropped() {
    let dir = scratch_dir("shell-profile");
    fs::create_dir_all(dir.join("Default")).unwrap();
    fs::write(dir.join("Default").join("History"), b"x").unwrap();

    drop(Window {
        profile: Some(dir.clone()),
        _lock: None,
    });
    assert!(!dir.exists());
}

#[test]
fn a_window_without_a_profile_removes_nothing() {
    drop(Window {
        profile: None,
        _lock: None,
    });
}

#[test]
fn leftover_profiles_are_swept_but_those_in_use_stay() {
    let temp = scratch_dir("shell-sweep");
    let [stale, used, other] = ["cm-profile-1", "cm-profile-2", "something-else"].map(|name| {
        let dir = temp.join(name);
        fs::create_dir_all(&dir).unwrap();
        dir
    });
    let _lock = InstanceLock::acquire(&used).unwrap();

    sweep_profiles(&temp);

    assert!(!stale.exists());
    assert!(used.exists() && other.exists());
}

#[cfg(not(windows))]
#[test]
fn without_windows_there_is_no_window() {
    assert!(open("http://127.0.0.1:1/", false).is_none());
    assert!(spawn_hidden(&[]).is_err());
}
