#[cfg(unix)]
use std::collections::BTreeMap;
#[cfg(unix)]
use std::ffi::{OsStr, OsString};
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

use super::path_dirs;
#[cfg(unix)]
use super::{
    sanitize_appimage_env_with, strip_appimage_entries_from_path_list, xdg_data_dirs_from,
};

#[test]
fn path_dirs_are_stable_and_include_user_bin() {
    let first = path_dirs();
    let second = path_dirs();
    assert_eq!(first, second);
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    if let Some(home) = home {
        let expected = PathBuf::from(home).join(".local/bin");
        assert!(first.contains(&expected));
    }
}

#[cfg(unix)]
#[test]
fn strips_appdir_and_empty_entries_from_path_lists() {
    let appdir = Path::new("/tmp/.mount_chipacgpnAGo");
    let only_appdir =
        OsStr::new("/tmp/.mount_chipacgpnAGo/usr/lib/:/tmp/.mount_chipacgpnAGo//usr/lib64/:");
    assert_eq!(
        strip_appimage_entries_from_path_list(only_appdir, Some(appdir)),
        None
    );

    let mixed = OsStr::new(
        "/tmp/.mount_chipacgpnAGo/usr/lib/:/usr/local/lib:/tmp/.mount_chipacgpnAGo/lib/:",
    );
    assert_eq!(
        strip_appimage_entries_from_path_list(mixed, Some(appdir)),
        Some(OsString::from("/usr/local/lib"))
    );
}

#[cfg(unix)]
#[test]
fn strips_stale_appimage_mounts_from_inherited_relaunch_env() {
    let new_appdir = Path::new("/tmp/.mount_chipacNEW123");
    let mut fake_env: BTreeMap<&str, OsString> = BTreeMap::new();
    fake_env.insert(
        "LD_LIBRARY_PATH",
        OsString::from(
            "/tmp/.mount_chipacNEW123/usr/lib/:/tmp/.mount_chipacOLD456/usr/lib/:/usr/lib:/tmp/appimage_extracted_deadbeef/lib/",
        ),
    );
    fake_env.insert(
        "PYTHONPATH",
        OsString::from(
            "/tmp/.mount_chipacNEW123/usr/share/pyshared/:/tmp/.mount_chipacOLD456/usr/share/pyshared/",
        ),
    );
    fake_env.insert(
        "PYTHONHOME",
        OsString::from("/tmp/.mount_chipacOLD456/usr/"),
    );
    fake_env.insert(
        "XDG_DATA_DIRS",
        OsString::from(
            "/tmp/.mount_chipacNEW123/usr/share/:/tmp/.mount_chipacOLD456/usr/share/:/usr/share",
        ),
    );

    let mut command = Command::new("pacman");
    sanitize_appimage_env_with(&mut command, Some(new_appdir), |key| {
        fake_env.get(key).cloned()
    });

    let envs: BTreeMap<String, Option<String>> = command
        .get_envs()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.map(|val| val.to_string_lossy().into_owned()),
            )
        })
        .collect();

    assert_eq!(
        envs.get("LD_LIBRARY_PATH"),
        Some(&Some("/usr/lib".to_owned()))
    );
    assert_eq!(envs.get("PYTHONPATH"), Some(&None));
    assert_eq!(envs.get("PYTHONHOME"), Some(&None));
    assert_eq!(
        envs.get("XDG_DATA_DIRS"),
        Some(&Some("/usr/share".to_owned()))
    );
}

#[cfg(unix)]
#[test]
fn strips_appimage_mounts_even_without_appdir() {
    let mut fake_env: BTreeMap<&str, OsString> = BTreeMap::new();
    fake_env.insert(
        "LD_LIBRARY_PATH",
        OsString::from("/tmp/.mount_chipacOLD456/usr/lib/:/usr/local/lib"),
    );
    fake_env.insert(
        "PYTHONHOME",
        OsString::from("/tmp/.mount_chipacOLD456/usr/"),
    );

    let mut command = Command::new("pacman");
    sanitize_appimage_env_with(&mut command, None, |key| fake_env.get(key).cloned());

    let envs: BTreeMap<String, Option<String>> = command
        .get_envs()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.map(|val| val.to_string_lossy().into_owned()),
            )
        })
        .collect();
    assert_eq!(
        envs.get("LD_LIBRARY_PATH"),
        Some(&Some("/usr/local/lib".to_owned()))
    );
    assert_eq!(envs.get("PYTHONHOME"), Some(&None));
}

#[cfg(unix)]
#[test]
fn sanitizes_appimage_env_without_clobbering_explicit_overrides() {
    let appdir = Path::new("/tmp/.mount_chipacgpnAGo");
    let mut fake_env: BTreeMap<&str, OsString> = BTreeMap::new();
    fake_env.insert("APPDIR", OsString::from("/tmp/.mount_chipacgpnAGo"));
    fake_env.insert(
        "APPIMAGE",
        OsString::from("/home/user/Chipacabra-x86_64.AppImage"),
    );
    fake_env.insert("ARGV0", OsString::from("./Chipacabra-x86_64.AppImage"));
    fake_env.insert("OWD", OsString::from("/home/user"));
    fake_env.insert(
        "LD_LIBRARY_PATH",
        OsString::from("/tmp/.mount_chipacgpnAGo/usr/lib/:/tmp/.mount_chipacgpnAGo/lib/:"),
    );
    fake_env.insert(
        "PYTHONHOME",
        OsString::from("/tmp/.mount_chipacgpnAGo/usr/"),
    );
    fake_env.insert(
        "PYTHONPATH",
        OsString::from("/tmp/.mount_chipacgpnAGo/usr/share/pyshared/:"),
    );
    fake_env.insert("PYTHONDONTWRITEBYTECODE", OsString::from("1"));
    fake_env.insert(
        "GTK_DATA_PREFIX",
        OsString::from("/tmp/.mount_chipacgpnAGo"),
    );
    fake_env.insert("GTK_THEME", OsString::from("Adwaita:dark"));
    fake_env.insert(
        "GIO_MODULE_DIR",
        OsString::from("/tmp/.mount_chipacgpnAGo//usr/lib/gio/modules"),
    );
    fake_env.insert(
        "XDG_DATA_DIRS",
        OsString::from("/tmp/.mount_chipacgpnAGo/usr/share:/usr/share:/usr/local/share"),
    );

    let mut command = Command::new("pacman");
    command.env("PYTHONPATH", "/custom/site");
    sanitize_appimage_env_with(&mut command, Some(appdir), |key| fake_env.get(key).cloned());

    let envs: BTreeMap<String, Option<String>> = command
        .get_envs()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.map(|val| val.to_string_lossy().into_owned()),
            )
        })
        .collect();

    assert_eq!(envs.get("LD_LIBRARY_PATH"), Some(&None));
    assert_eq!(envs.get("PYTHONHOME"), Some(&None));
    assert_eq!(envs.get("PYTHONDONTWRITEBYTECODE"), Some(&None));
    assert_eq!(envs.get("GTK_DATA_PREFIX"), Some(&None));
    assert_eq!(envs.get("GTK_THEME"), Some(&None));
    assert_eq!(envs.get("GIO_MODULE_DIR"), Some(&None));
    assert_eq!(envs.get("APPDIR"), Some(&None));
    assert_eq!(envs.get("APPIMAGE"), Some(&None));
    assert_eq!(envs.get("ARGV0"), Some(&None));
    assert_eq!(envs.get("OWD"), Some(&None));
    assert_eq!(
        envs.get("PYTHONPATH"),
        Some(&Some("/custom/site".to_owned()))
    );
    assert_eq!(
        envs.get("XDG_DATA_DIRS"),
        Some(&Some("/usr/share:/usr/local/share".to_owned()))
    );
}

#[cfg(unix)]
#[test]
fn xdg_data_dirs_strips_appdir_and_falls_back_to_defaults() {
    let appdir = Path::new("/tmp/.mount_chipac");
    let dirs = xdg_data_dirs_from(
        Some(OsStr::new(
            "/tmp/.mount_chipac/usr/share:/usr/share:/usr/share:/usr/local/share",
        )),
        Some(appdir),
    );
    assert_eq!(
        dirs,
        vec![
            PathBuf::from("/usr/share"),
            PathBuf::from("/usr/local/share")
        ]
    );
    let fallback = xdg_data_dirs_from(
        Some(OsStr::new("/tmp/.mount_chipac/usr/share:")),
        Some(appdir),
    );
    assert_eq!(
        fallback,
        vec![
            PathBuf::from("/usr/local/share"),
            PathBuf::from("/usr/share")
        ]
    );
}
