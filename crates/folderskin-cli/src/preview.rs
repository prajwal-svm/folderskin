//! Pictures as the folders the app makes of them: one preview each, a contact sheet of many,
//! and putting one on a folder.

use crate::error::CliError;
use folderskin_core::apply::{apply_icon, refresh_shell_icons_now, ApplyError};
use folderskin_core::compositor::{Style, ICON_SIZES};
use folderskin_core::matte;
use folderskin_tools::skin::Skin;
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};

/// The side of a preview, in pixels.
pub const PREVIEW_SIZE: u32 = 512;

/// Which folder artwork goes on for this run, as its place in [`Style::ALL`]: `--look`, or the
/// folder chosen in the app. Set once, before the command runs.
static LOOK: AtomicU8 = AtomicU8::new(0);

/// Puts artwork on the folder of `style` for the rest of the run.
pub fn set_look(style: Style) {
    let at = Style::ALL.iter().position(|s| *s == style).unwrap_or(0);
    LOOK.store(at as u8, Ordering::Relaxed);
}

/// The folder artwork goes on in this run, as the app would put it.
pub fn look() -> Style {
    Style::ALL
        .get(usize::from(LOOK.load(Ordering::Relaxed)))
        .copied()
        .unwrap_or(Style::Mac)
}

/// What a picture becomes on the folder of `style`, in words: artwork on FolderSkin's folder or
/// on Windows', or a finished folder used as it is.
pub fn becomes(skin: &Skin, style: Style) -> &'static str {
    match (skin, style) {
        (Skin::Folder(_), _) => skin.describe(),
        (Skin::Artwork(_), Style::Mac) => "artwork on FolderSkin's folder",
        (Skin::Artwork(_), Style::Windows) => "artwork on Windows' folder",
        (Skin::Artwork(_), Style::Linux) => "artwork on the Linux folder",
    }
}

/// A contact sheet's cells and columns.
const CELL: u32 = 256;
const COLUMNS: u32 = 4;
/// Light grey, not transparency, which most viewers draw black: a cut-out that went into a dark
/// coat would look whole there.
const SHEET_GREY: [u8; 3] = [236, 236, 236];

pub fn read_picture(path: &Path) -> Result<RgbaImage, CliError> {
    if path.is_dir() {
        return Err(CliError::folder_not_file("read the picture", path));
    }
    image::open(path)
        .map(|i| i.to_rgba8())
        .map_err(|e| unreadable(path, &e))
}

pub fn unreadable(path: &Path, e: &image::ImageError) -> CliError {
    match e {
        // The decoder ran out of picture: the file is there, just cut short.
        image::ImageError::IoError(io) if io.kind() == std::io::ErrorKind::UnexpectedEof => {
            CliError::fixable(
                "image_unreadable",
                "That picture can't be read.",
                format!("{} ends early: the file is cut short.", path.display()),
            )
            .fix("Download, copy or export it again, then run the command again.")
        }
        image::ImageError::IoError(io) => CliError::io("read the picture", path, io),
        image::ImageError::Unsupported(_) => CliError::fixable(
            "image_unreadable",
            "That picture can't be read.",
            format!("{} isn't a PNG, JPEG or WebP picture.", path.display()),
        )
        .fix("Save it as PNG, JPEG or WebP and try again."),
        other => CliError::fixable(
            "image_unreadable",
            "That picture can't be read.",
            format!("{}: {other}.", path.display()),
        )
        .fix("Open it in an image editor and save it again as PNG."),
    }
}

/// A picture the way the app takes it; the error says why it can't be one.
pub fn skin(img: RgbaImage, focus: (f32, f32), path: &Path) -> Result<Skin, CliError> {
    Skin::from_picture(img, focus).map_err(|why| {
        CliError::fixable(
            "image_empty",
            "There is nothing in that picture to put on a folder.",
            format!("{} {why}.", path.display()),
        )
    })
}

/// Draws `picture` as the folder the app makes of it into `dir`/`<its name>.png`, and says what
/// the app would do with it.
pub fn preview(picture: &Path, dir: &Path) -> Result<(PathBuf, &'static str), CliError> {
    let skin = skin(read_picture(picture)?, (0.5, 0.5), picture)?;
    std::fs::create_dir_all(dir).map_err(|e| CliError::io("make the previews folder", dir, &e))?;
    let dest = dir
        .join(picture.file_name().unwrap_or_default())
        .with_extension("png");
    std::fs::write(&dest, skin.preview_png_in(PREVIEW_SIZE, look()))
        .map_err(|e| CliError::io("save the preview", &dest, &e))?;
    Ok((dest, becomes(&skin, look())))
}

/// Every preview in `previews`, `CELL` px square, `COLUMNS` to a row, in the order given.
pub fn contact_sheet(previews: &[PathBuf], dest: &Path) -> Result<(), CliError> {
    if previews.is_empty() {
        return Ok(());
    }
    let n = previews.len() as u32;
    let columns = COLUMNS.min(n);
    let rows = n.div_ceil(columns);
    let [r, g, b] = SHEET_GREY;
    let mut sheet = RgbaImage::from_pixel(CELL * columns, CELL * rows, image::Rgba([r, g, b, 255]));
    for (i, path) in previews.iter().enumerate() {
        let img = read_picture(path)?;
        let tile = image::imageops::resize(&img, CELL, CELL, image::imageops::FilterType::Lanczos3);
        let (col, row) = (i as u32 % columns, i as u32 / columns);
        image::imageops::replace(
            &mut sheet,
            &matte::flatten(&tile, SHEET_GREY),
            i64::from(col * CELL),
            i64::from(row * CELL),
        );
    }
    sheet.save(dest).map_err(|e| match e {
        image::ImageError::IoError(io) => CliError::io("save the contact sheet", dest, &io),
        other => CliError::bug("The contact sheet couldn't be encoded.", other.to_string()),
    })
}

/// Puts `picture` on `folder`, as the app does, and says what it became. `-` reads the picture
/// from standard input, as every image command does. A drive's root gets the picture as the
/// drive's own icon, drawn on its shape as the app draws it (docs/DRIVES.md).
pub fn apply(folder: &Path, picture: &Path, focus: (f32, f32)) -> Result<&'static str, CliError> {
    let (img, _) = crate::images::load(picture)?;
    let skin = skin(img, focus, picture)?;
    let (icons, what) = match folderskin_core::drive::detect::drive_at(folder) {
        Some(drive) => (
            skin.icon_set_on_drive(&ICON_SIZES, drive.shape),
            skin.describe_on_drive(),
        ),
        None => (
            skin.icon_set_in(&ICON_SIZES, look()),
            becomes(&skin, look()),
        ),
    };
    apply_icon(folder, &icons).map_err(|e| apply_error(folder, e))?;
    refresh_shell_icons_now();
    Ok(what)
}

pub fn apply_error(folder: &Path, e: ApplyError) -> CliError {
    match e {
        ApplyError::NotADirectory(_) => CliError::fixable(
            "not_a_folder",
            "That isn't a folder.",
            format!("{} doesn't exist or isn't a folder.", folder.display()),
        )
        .fix("Give the path of a folder that exists."),
        ApplyError::Refused(why) => {
            let fix = if why.contains("UTF-") {
                "Save its desktop.ini as UTF-8 or UTF-16 (in Notepad: Save as, then Encoding), \
                 then run the command again."
            } else if why.contains("Mirror files") {
                "Pick a folder on a disk of this computer instead."
            } else {
                "Pick one of your own folders instead, such as one inside Documents."
            };
            CliError::fixable(
                "apply_refused",
                "FolderSkin won't change that folder's icon.",
                crate::tools::sentence_about(&why, &[folder]),
            )
            .fix(fix)
        }
        // A step in a folder that is there, so "isn't there" would be wrong: the step says itself.
        ApplyError::IconFile(ref io) | ApplyError::FolderFile(_, ref io) | ApplyError::Mark(ref io)
            if !matches!(
                io.kind(),
                std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::StorageFull
            ) =>
        {
            CliError::environment(
                "apply_failed",
                "The folder's icon wasn't changed.",
                crate::tools::sentence_about(&e.to_string(), &[folder]),
            )
            .fix(
                "Try again. If the folder is on a network drive that keeps refusing, pick one on a \
                 disk of this computer.",
            )
        }
        ApplyError::Io(io)
        | ApplyError::IconFile(io)
        | ApplyError::FolderFile(_, io)
        | ApplyError::Mark(io) => CliError::io("change the folder's icon", folder, &io),
        ApplyError::Platform(why) => {
            CliError::environment("apply_failed", "The system didn't take the new icon.", why)
                .fix("Try again; if it keeps happening, apply it from the app, which says more.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_has_a_cell_for_every_preview() {
        let dir = std::env::temp_dir().join(format!("fs-sheet-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut previews = Vec::new();
        for i in 0..5u8 {
            let p = dir.join(format!("{i}.png"));
            RgbaImage::from_pixel(64, 64, image::Rgba([i * 40, 90, 200, 255]))
                .save(&p)
                .unwrap();
            previews.push(p);
        }
        contact_sheet(&previews, &dir.join("_sheet.png")).unwrap();
        let sheet = image::open(dir.join("_sheet.png")).unwrap();
        assert_eq!((sheet.width(), sheet.height()), (CELL * 4, CELL * 2));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn what_a_picture_becomes_names_the_folder_it_goes_on() {
        let art = RgbaImage::from_pixel(64, 60, image::Rgba([40, 120, 200, 255]));
        let skin = skin(art, (0.5, 0.5), Path::new("a.png")).unwrap();
        assert_eq!(becomes(&skin, Style::Mac), "artwork on FolderSkin's folder");
        assert_eq!(becomes(&skin, Style::Windows), "artwork on Windows' folder");
        assert_eq!(becomes(&skin, Style::Linux), "artwork on the Linux folder");
    }

    #[test]
    fn a_refusal_says_why_in_a_sentence_and_what_to_do() {
        let folder = Path::new(r"C:\x\utf16");
        let e = apply_error(
            folder,
            ApplyError::Refused(format!(
                "{} is neither UTF-8 nor UTF-16 text, so FolderSkin will not rewrite it",
                folder.join("desktop.ini").display()
            )),
        );
        assert_eq!(e.code, "apply_refused");
        assert!(
            e.why.starts_with(r"C:\x\utf16"),
            "the path as written: {e:?}"
        );
        assert!(e.why.ends_with("rewrite it."), "{e:?}");
        assert!(e.fix[0].contains("UTF-8 or UTF-16"), "{e:?}");
        let e = apply_error(
            folder,
            ApplyError::Refused("this is your home folder. Pick a folder inside it instead".into()),
        );
        assert!(e.why.starts_with("This is your home folder"), "{e:?}");
        assert_eq!(e.fix.len(), 1, "{e:?}");
    }

    #[test]
    fn a_step_the_drive_refused_is_not_a_missing_folder() {
        let folder = Path::new(r"Z:\Shared\Documents");
        let not_found = || std::io::Error::from(std::io::ErrorKind::NotFound);
        let e = apply_error(folder, ApplyError::FolderFile("desktop.ini", not_found()));
        assert_eq!(e.code, "apply_failed");
        assert!(e.why.contains("folder's desktop.ini"), "{e:?}");
        let full = std::io::Error::from(std::io::ErrorKind::StorageFull);
        assert_eq!(apply_error(folder, ApplyError::IconFile(full)).code, "io");
    }

    #[test]
    fn a_picture_that_isnt_there_says_so() {
        let e = read_picture(Path::new("/definitely/not/here.png")).unwrap_err();
        assert_eq!(e.code, "io");
        assert!(e.why.contains("here.png"), "{e:?}");
    }
}
