//! Cargo consumers own separate output directories. Only the CLI publishes WIT.
use crate::{CURRENT, events};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(crate) fn write_changed(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(tmp) = stage(path, bytes)? {
        tmp.persist(path)?;
    }
    Ok(())
}

fn stage(path: &Path, bytes: &[u8]) -> io::Result<Option<tempfile::NamedTempFile>> {
    match fs::read(path) {
        Ok(old) if old == bytes => return Ok(None),
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut tmp =
        tempfile::NamedTempFile::new_in(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    if let Ok(meta) = path.metadata() {
        tmp.as_file().set_permissions(meta.permissions())?;
    }
    tmp.write_all(bytes)?;
    Ok(Some(tmp))
}

impl events::Contract {
    pub fn wit_dir(&self) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../crates/pumpkin-plugin-wit")
            .join(format!("v{}", self.version))
    }

    /// Check or publish only the development event interface and its ABI additions.
    pub fn sync_events(&self, check: bool) -> Result<()> {
        let events = events::collect()?;
        let (files, _) = self.package(self.render(&events)?)?;
        let path = self.wit_dir().join("event.wit");
        let contents = files[Path::new("event.wit")].as_bytes();
        if check {
            if self.read_lock()?.len() != events.len() || fs::read(&path)? != contents {
                return Err(format!("v{} event WIT or ABI lock is stale", self.version).into());
            }
        } else {
            // Prepare the WIT first. If its final rename fails, undo any ABI append.
            let staged = stage(&path, contents)?;
            let lock = Path::new(self.lock);
            let previous = fs::read(lock)?;
            self.resolve_and_update(&events)?;
            if let Some(tmp) = staged
                && let Err(error) = tmp.persist(&path)
            {
                write_changed(lock, &previous)?;
                return Err(error.into());
            }
        }
        Ok(())
    }

    // Resolve the entire package before replacing any output. event.wit may be
    // missing or stale, so it must never participate in generating its successor.
    fn package(&self, event: String) -> Result<(BTreeMap<PathBuf, String>, wit_parser::Resolve)> {
        let dir = self.wit_dir();
        let mut files = BTreeMap::from([(PathBuf::from("event.wit"), event)]);
        for file in fs::read_dir(&dir)? {
            let file = file?;
            let path = file.path();
            if path.extension().is_some_and(|ext| ext == "wit") && !path.ends_with("event.wit") {
                files.insert(file.file_name().into(), fs::read_to_string(path)?);
            }
        }
        let mut sources = wit_parser::SourceMap::new();
        for (name, contents) in &files {
            sources.push(name, contents.as_str());
        }
        let group = sources.parse().map_err(|(_, e)| e)?;
        let mut resolve = wit_parser::Resolve::default();
        resolve.push_group(group)?;
        Ok((files, resolve))
    }
}

pub enum BindingTarget {
    Host,
    Sdk,
}

/// Prepare inputs for the native, Wasmtime and guest binding macros.
pub fn prepare_bindings(target: BindingTarget) -> Result<()> {
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo did not set OUT_DIR")?);
    let dir = out.join("wit");
    println!("cargo::rerun-if-changed={}", events::SOURCE);
    println!("cargo::rerun-if-changed={}", CURRENT.lock);
    println!("cargo::rerun-if-changed={}", CURRENT.wit_dir().display());
    let events = events::collect()?;
    let (resolved, wit) = CURRENT.compile(&events)?;
    let (files, package) = CURRENT.package(wit)?;
    let registrations = match target {
        BindingTarget::Host => events::bindings::host(&resolved),
        BindingTarget::Sdk => events::bindings::sdk(&resolved, &package)?,
    };
    fs::create_dir_all(&dir)?;
    for (name, contents) in &files {
        write_changed(&dir.join(name), contents.as_bytes())?;
    }
    // Cargo keeps OUT_DIR across builds, including interfaces removed upstream.
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "wit")
            && !files.contains_key(Path::new(&entry.file_name()))
        {
            fs::remove_file(path)?;
        }
    }
    // All three bindgen macros parse a string literal before env! can expand.
    let bindings = format!(
        r#"macro_rules! plugin_bindgen {{
    ($($generator:ident)::+ {{ $($options:tt)* }}) => {{
        $($generator)::+!({{ path: {dir:?}, $($options)* }});
    }};
}}
"#
    );
    write_changed(&out.join("event_bindings.rs"), registrations.as_bytes())?;
    write_changed(&out.join("wit_path.rs"), bindings.as_bytes())?;
    Ok(())
}
