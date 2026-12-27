//! Linux folder icons: a `.directory` desktop entry plus a GIO metadata attribute.
//!
//! There is no single mechanism. KDE's Dolphin reads `Icon=` from a `.directory` file in the
//! folder; Nautilus, Nemo and Caja read the `metadata::custom-icon` GIO attribute instead. So
//! both are written, pointing at the same PNG we drop in the folder.
//!
//! `.directory` is a shared file — it can carry `Name`, `Comment`, sort order and more — so its
//! contents come from pure functions that edit only our own lines. They compile on every OS and
//! are unit-tested there, which is the only way this logic gets covered on a macOS dev machine.
//! So is [`prepare`], which encodes the PNG once for any number of folders.

use super::ApplyError;
use crate::compositor::IconSet;
use std::path::Path;

/// The PNG FolderSkin writes into the folder for both mechanisms to point at.
pub const PNG_NAME: &str = ".folderskin.png";
/// The desktop entry Dolphin reads folder appearance from.
pub const DIRECTORY_NAME: &str = ".directory";
/// Comment line that identifies the lines FolderSkin owns.
pub const MARKER: &str = "# managed by FolderSkin";
/// The desktop entry group that holds `Icon=`.
pub const SECTION: &str = "[Desktop Entry]";
/// Size of the PNG written to the folder: big enough for any file manager's largest view.
pub const PNG_SIZE: u32 = 512;

/// The desktop entry key that names the folder's icon. Desktop entry keys are case-sensitive.
const ICON_KEY: &str = "Icon";

/// The bytes of `.folderskin.png` for `icons`: its [`PNG_SIZE`] px size.
pub fn prepare(icons: &IconSet) -> Result<Vec<u8>, ApplyError> {
    icons
        .png(PNG_SIZE)
        .ok_or_else(|| ApplyError::Platform(format!("the rendered icon has no {PNG_SIZE} px size")))
}

/// A whole `.directory` that points at `icon_abs`.
///
/// This is the file written when the folder has no `.directory` of its own, or only one we
/// wrote earlier.
pub fn directory_file_contents(icon_abs: &Path) -> String {
    directory_file_with_icon("", icon_abs)
}

/// `existing` with `Icon=` pointed at `icon_abs` and our marker appended.
///
/// Every other key, group and comment is preserved: a `.directory` often carries the folder's
/// display name or sort order, and losing that to an icon change would be indefensible.
pub fn directory_file_with_icon(existing: &str, icon_abs: &Path) -> String {
    let icon_line = format!("{ICON_KEY}={}", icon_abs.display());
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut seen_section = false;
    let mut inserted = false;

    for line in existing.lines() {
        let trimmed = line.trim();

        if is_header(trimmed) {
            // Our lines belong in [Desktop Entry], so they go in as the next group starts.
            if in_section && !inserted {
                out.push(icon_line.clone());
                out.push(MARKER.to_string());
                inserted = true;
            }
            in_section = is_our_section(trimmed);
            seen_section |= in_section;
            out.push(line.to_string());
            continue;
        }

        // Drop our own marker wherever it sits, and any Icon= in the group we own — that key
        // is exactly what we are replacing.
        if trimmed == MARKER {
            continue;
        }
        if in_section && key_of(trimmed) == Some(ICON_KEY) {
            continue;
        }
        out.push(line.to_string());
    }

    if in_section && !inserted {
        out.push(icon_line.clone());
        out.push(MARKER.to_string());
        inserted = true;
    }
    if !seen_section {
        // No [Desktop Entry] at all: the spec wants that group first in the file.
        let mut head = vec![SECTION.to_string(), icon_line, MARKER.to_string()];
        head.append(&mut out);
        out = head;
        inserted = true;
    }
    debug_assert!(inserted, "our lines must end up somewhere");

    join_lines(&out)
}

/// True when `contents` is a file FolderSkin wrote and nothing else has added to.
///
/// Stricter than "carries our marker": applying to someone else's `.directory` leaves the
/// marker in a file full of their keys, and that file must survive a revert. Only a file whose
/// every line is our marker, an `Icon=` or the group header can safely be deleted outright.
pub fn is_ours(contents: &str) -> bool {
    let mut marked = false;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == MARKER {
            marked = true;
            continue;
        }
        if is_our_section(trimmed) {
            continue;
        }
        if key_of(trimmed) == Some(ICON_KEY) {
            continue;
        }
        return false;
    }
    marked
}

/// `existing` with FolderSkin's lines removed, or `None` when the file should be deleted.
///
/// Only our marker and an `Icon=` that names our own PNG are removed, so a user who later
/// pointed the key at their own artwork keeps it. `None` is returned when nothing but group
/// headers would be left.
pub fn directory_file_without_ours(existing: &str) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;

    for line in existing.lines() {
        let trimmed = line.trim();

        if is_header(trimmed) {
            in_section = is_our_section(trimmed);
            out.push(line.to_string());
            continue;
        }
        if trimmed == MARKER {
            continue;
        }
        if in_section && is_our_icon(trimmed) {
            continue;
        }
        out.push(line.to_string());
    }

    let empty = out
        .iter()
        .all(|line| line.trim().is_empty() || is_header(line.trim()));
    if empty {
        return None;
    }
    Some(join_lines(&out))
}

/// True for a `[Group]` header line.
fn is_header(trimmed: &str) -> bool {
    trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2
}

/// True for the `[Desktop Entry]` header.
fn is_our_section(trimmed: &str) -> bool {
    trimmed == SECTION
}

/// The key of a `key=value` line, trimmed; `None` for anything else.
fn key_of(trimmed: &str) -> Option<&str> {
    trimmed.split_once('=').map(|(key, _)| key.trim())
}

/// True for an `Icon=` line whose value names the PNG FolderSkin writes.
fn is_our_icon(trimmed: &str) -> bool {
    let Some((key, value)) = trimmed.split_once('=') else {
        return false;
    };
    key.trim() == ICON_KEY && Path::new(value.trim()).file_name() == Some(PNG_NAME.as_ref())
}

/// Joins `lines` with LF, including a trailing one, as the desktop entry spec wants.
fn join_lines(lines: &[String]) -> String {
    let mut out = String::new();
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// True when a revert would take something off: FolderSkin's PNG, or its lines in `.directory`
/// (its text, if the folder has one). Someone else's `Icon=` doesn't count, since a revert leaves
/// it alone.
pub fn would_revert(directory: Option<&str>, png_exists: bool) -> bool {
    png_exists
        || directory
            .is_some_and(|d| is_ours(d) || directory_file_without_ours(d).as_deref() != Some(d))
}

#[cfg(target_os = "linux")]
pub use imp::{apply, has_custom_icon, revert};

#[cfg(target_os = "linux")]
mod imp {
    use super::{
        directory_file_contents, directory_file_with_icon, directory_file_without_ours, is_ours,
        would_revert, DIRECTORY_NAME, PNG_NAME,
    };
    use crate::apply::paths::{failed, read_text_if_present, remove, write_over};
    use crate::apply::ApplyError;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    /// GIO attribute Nautilus, Nemo and Caja read a per-folder icon from.
    const GIO_KEY: &str = "metadata::custom-icon";

    /// Writes the PNG (the [`prepare`](super::prepare)d bytes) and `.directory`, then sets the
    /// GIO attribute if `gio` is installed.
    ///
    /// A `.directory` that can't be read as text is refused before anything in the folder changes,
    /// and an apply that fails part-way puts back the PNG that was there, or takes its own away:
    /// a PNG left on its own would pass for a skin.
    pub fn apply(folder: &Path, png: &[u8]) -> Result<(), ApplyError> {
        let png_path = folder.join(PNG_NAME);
        let entry_path = folder.join(DIRECTORY_NAME);
        let contents = match read_text_if_present(&entry_path)? {
            // Somebody else's file: edit their Icon= in place instead of replacing the file.
            Some(existing) if !is_ours(&existing) => directory_file_with_icon(&existing, &png_path),
            _ => directory_file_contents(&png_path),
        };

        let png_before = std::fs::read(&png_path);
        let written = write_over(&png_path, png)
            .map_err(|e| failed(folder, e, ApplyError::IconFile))
            .and_then(|()| {
                write_over(&entry_path, contents.as_bytes())
                    .map_err(|e| failed(folder, e, entry_step))
            });
        if let Err(e) = written {
            match png_before {
                Ok(before) => {
                    let _ = write_over(&png_path, &before);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    let _ = remove(&png_path);
                }
                // One that's there and can't be read isn't known to be ours to touch.
                Err(_) => {}
            }
            return Err(e);
        }

        set_gio_icon(folder, &png_path);
        Ok(())
    }

    /// A failure to change the `.directory`, as the step it is.
    fn entry_step(e: std::io::Error) -> ApplyError {
        ApplyError::FolderFile(DIRECTORY_NAME, e)
    }

    /// True when the folder wears an icon `revert` would take off: FolderSkin's files, or a GIO
    /// custom icon, which a revert unsets whoever set it.
    pub fn has_custom_icon(folder: &Path) -> bool {
        let directory = read_text_if_present(&folder.join(DIRECTORY_NAME))
            .ok()
            .flatten();
        would_revert(directory.as_deref(), folder.join(PNG_NAME).exists()) || has_gio_icon(folder)
    }

    /// `gio info -a metadata::custom-icon <folder>` lists the attribute only when it's set.
    fn has_gio_icon(folder: &Path) -> bool {
        let Some(gio) = gio_on_path() else {
            return false;
        };
        Command::new(gio)
            .arg("info")
            .arg("-a")
            .arg(GIO_KEY)
            .arg(folder)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map(|out| {
                out.status.success()
                    && String::from_utf8_lossy(&out.stdout).contains(&format!("{GIO_KEY}:"))
            })
            .unwrap_or(false)
    }

    /// Removes our `.directory` lines, the PNG and the GIO attribute.
    pub fn revert(folder: &Path) -> Result<(), ApplyError> {
        let entry_path = folder.join(DIRECTORY_NAME);
        if let Some(existing) = read_text_if_present(&entry_path)? {
            let left = if is_ours(&existing) {
                None
            } else {
                directory_file_without_ours(&existing)
            };
            match left {
                None => remove(&entry_path),
                Some(left) if left != existing => write_over(&entry_path, left.as_bytes()),
                Some(_) => Ok(()),
            }
            .map_err(|e| failed(folder, e, entry_step))?;
        }
        remove(&folder.join(PNG_NAME)).map_err(|e| failed(folder, e, ApplyError::IconFile))?;

        unset_gio_icon(folder);
        Ok(())
    }

    /// `file://` URI for a local path, percent-encoding everything GIO would misread
    /// (spaces, `#`, `%`, `?` and non-ASCII bytes).
    pub fn file_uri(path: &Path) -> String {
        use std::os::unix::ffi::OsStrExt;
        let mut out = String::from("file://");
        for &b in path.as_os_str().as_bytes() {
            let keep = b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b'~');
            if keep {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    /// `gio set <folder> metadata::custom-icon file://<png>`; ignored when it fails.
    ///
    /// The `.directory` file already covers Dolphin, and a GNOME-less box has no `gio` at all,
    /// so this is an extra rather than a step the apply depends on.
    fn set_gio_icon(folder: &Path, png: &Path) {
        let Some(gio) = gio_on_path() else {
            return;
        };
        let uri = file_uri(png);
        let _ = quiet(&mut Command::new(gio))
            .arg("set")
            .arg(folder)
            .arg(GIO_KEY)
            .arg(uri)
            .status();
    }

    /// `gio set -t unset <folder> metadata::custom-icon`; ignored when it fails.
    fn unset_gio_icon(folder: &Path) {
        let Some(gio) = gio_on_path() else {
            return;
        };
        let _ = quiet(&mut Command::new(gio))
            .arg("set")
            .arg("-t")
            .arg("unset")
            .arg(folder)
            .arg(GIO_KEY)
            .status();
    }

    /// Keeps `gio`'s chatter out of the app's stdio.
    fn quiet(command: &mut Command) -> &mut Command {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
    }

    /// The `gio` executable on `PATH`, if there is one.
    fn gio_on_path() -> Option<PathBuf> {
        use std::os::unix::fs::PermissionsExt;

        let path = std::env::var_os("PATH")?;
        std::env::split_paths(&path)
            .map(|dir| dir.join("gio"))
            .find(|candidate| {
                std::fs::metadata(candidate)
                    .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false)
            })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::apply::paths::virtual_drive::{with, Drive};
        use crate::apply::tempfile_dir;
        use std::os::unix::fs::PermissionsExt;

        /// Every file in `folder` with what's in it.
        fn left_in(folder: &Path) -> Vec<(String, Vec<u8>)> {
            let mut files: Vec<_> = std::fs::read_dir(folder)
                .unwrap()
                .map(|e| e.unwrap())
                .map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    (name, std::fs::read(e.path()).unwrap())
                })
                .collect();
            files.sort();
            files
        }

        /// A mount with no renaming over a file, and one that won't have `.directory` at all: the
        /// first takes the skin, and the second says so and is left as it was, whether the folder
        /// was plain, had a `.directory` of its own or wore another skin.
        #[test]
        fn a_mount_that_wont_replace_a_file_is_written_into_or_left_as_it_was() {
            let theirs = "[Desktop Entry]\nName=Pics\n";
            for (own, skinned) in [(None, false), (Some(theirs), false), (None, true)] {
                let folder = tempfile_dir();
                if let Some(own) = own {
                    std::fs::write(folder.join(DIRECTORY_NAME), own).unwrap();
                }
                if skinned {
                    apply(&folder, b"the first skin").unwrap();
                }
                let before = left_in(&folder);

                let e = with(Drive::CantWrite(5), || apply(&folder, b"a skin")).unwrap_err();
                assert!(matches!(e, ApplyError::FolderFile(DIRECTORY_NAME, _)));
                assert!(e.to_string().contains("folder's .directory: "), "{e}");
                assert_eq!(left_in(&folder), before);

                with(Drive::CantReplace(5), || apply(&folder, b"a skin")).unwrap();
                assert!(has_custom_icon(&folder));
                assert_eq!(std::fs::read(folder.join(PNG_NAME)).unwrap(), b"a skin");
                with(Drive::CantReplace(5), || revert(&folder)).unwrap();
                let left = left_in(&folder);
                match own {
                    Some(own) => assert_eq!(left, [(DIRECTORY_NAME.into(), own.into())]),
                    None => assert!(left.is_empty(), "{left:?}"),
                }
            }
        }

        #[test]
        fn a_directory_file_it_wont_rewrite_is_refused_before_anything_changes() {
            let folder = tempfile_dir();
            // Latin-1, not UTF-8.
            std::fs::write(
                folder.join(DIRECTORY_NAME),
                b"[Desktop Entry]\nName=caf\xe9\n",
            )
            .unwrap();
            let before = left_in(&folder);
            let e = apply(&folder, b"a skin").unwrap_err();
            assert!(matches!(e, ApplyError::Refused(_)), "{e:?}");
            assert_eq!(left_in(&folder), before);
            assert!(!folder.join(PNG_NAME).exists());
        }

        /// The disk's own refusal, no stand-in: a folder nothing can be written in.
        #[test]
        fn a_folder_that_cant_be_written_in_says_so_and_is_left_alone() {
            let folder = tempfile_dir();
            let mode =
                |m| std::fs::set_permissions(&*folder, PermissionsExt::from_mode(m)).unwrap();
            mode(0o555);
            // Root may write anywhere, so there's nothing to see as root.
            if std::fs::write(folder.join("x"), b"x").is_ok() {
                mode(0o755);
                return;
            }
            let applied = apply(&folder, b"a skin");
            mode(0o755);
            match applied {
                Err(ApplyError::IconFile(e)) => {
                    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied)
                }
                other => panic!("{other:?}"),
            }
            assert!(left_in(&folder).is_empty());
        }
    }
}
