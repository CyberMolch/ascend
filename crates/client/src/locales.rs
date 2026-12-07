//! `locales/`: the user's `<tag>.ftl` over a shipped language and the fonts in `locales/fonts/` (blocking).

use std::{
    fs::{self, OpenOptions},
    io::{self, ErrorKind, Write},
    path::Path,
};

const MAX_FTL: u64 = 512 * 1024;
const MAX_FONT: u64 = 32 * 1024 * 1024;

/// `<tag>.ftl` in `dir`, its lines ending in `\n`; `None` when absent, too big or not UTF-8.
pub fn read(dir: &Path, tag: &str) -> Option<String> {
    let path = dir.join(format!("{tag}.ftl"));
    let text = String::from_utf8(bounded(&path, MAX_FTL)?).inspect_err(|_| log::warn!("skipped {tag}.ftl: not UTF-8")).ok()?;
    Some(text.replace("\r\n", "\n"))
}

/// Each `.ttf` and `.otf` in `dir/fonts`, by its file name.
pub fn fonts(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let Ok(entries) = fs::read_dir(dir.join("fonts")) else { return Vec::new() };
    let font =
        |name: &str| Path::new(name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"));
    entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok().filter(|name| font(name))?;
            Some((name, bounded(&entry.path(), MAX_FONT)?))
        })
        .collect()
}

/// Writes `<tag>.ftl` into `dir`, never over a file there; `false` when one is.
pub fn export(dir: &Path, tag: &str, text: &str) -> io::Result<bool> {
    fs::create_dir_all(dir)?;
    let path = dir.join(format!("{tag}.ftl"));
    let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(false),
        Err(error) => return Err(error),
    };
    // A cut file would block the next export.
    file.write_all(text.as_bytes()).inspect_err(|_| drop(fs::remove_file(&path)))?;
    Ok(true)
}

/// A file's bytes, at most `most` of them; a missing file quietly `None`.
fn bounded(path: &Path, most: u64) -> Option<Vec<u8>> {
    let read = fs::metadata(path).and_then(|meta| if meta.len() > most { Err(io::Error::other("too big")) } else { fs::read(path) });
    read.inspect_err(|error| {
        if error.kind() != ErrorKind::NotFound {
            log::warn!("skipped {}: {error}", path.file_name().unwrap_or_default().to_string_lossy());
        }
    })
    .ok()
}

#[cfg(test)]
mod tests {
    use std::{env, path::PathBuf};

    use super::*;

    fn dir(label: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("impulse-locales-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("fonts")).unwrap();
        dir
    }

    #[test]
    fn a_languages_file_is_read_whole_unless_too_big_or_not_utf8() {
        let dir = dir("read");
        fs::write(dir.join("pt-BR.ftl"), "hello = Olá\r\nbye = Tchau\r\n").unwrap();
        fs::write(dir.join("de.ftl"), vec![b'a'; MAX_FTL as usize + 1]).unwrap();
        fs::write(dir.join("fr.ftl"), [0xff, 0xfe, b'x']).unwrap();
        assert_eq!(read(&dir, "pt-BR").as_deref(), Some("hello = Olá\nbye = Tchau\n"));
        assert!(read(&dir, "de").is_none() && read(&dir, "fr").is_none() && read(&dir, "it").is_none());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fonts_are_the_ttf_and_otf_files() {
        let dir = dir("fonts");
        for name in ["Custom.TTF", "Extra.otf", "notes.txt"] {
            fs::write(dir.join("fonts").join(name), b"font").unwrap();
        }
        let mut names: Vec<_> = fonts(&dir).into_iter().map(|(name, _)| name).collect();
        names.sort();
        assert_eq!(names, ["Custom.TTF", "Extra.otf"]);
        assert!(fonts(&dir.join("missing")).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn export_writes_a_languages_file_once_and_never_overwrites() {
        let dir = dir("export");
        let target = dir.join("locales");
        assert!(export(&target, "pl", "hello = First\n").unwrap());
        assert!(!export(&target, "pl", "hello = Second\n").unwrap());
        assert_eq!(fs::read_to_string(target.join("pl.ftl")).unwrap(), "hello = First\n");
        assert!(export(&target, "en", "hello = Hi\n").unwrap(), "another language has a file of its own");
        fs::remove_dir_all(&dir).unwrap();
    }
}
