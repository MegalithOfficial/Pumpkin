//! Cargo consumers own separate output directories. Only the CLI publishes WIT.
use crate::{CURRENT, events, operations};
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

    /// Check or publish only the interfaces generated from plugin Rust sources.
    pub fn sync_events(&self, check: bool) -> Result<()> {
        self.sync_package(check, BTreeMap::new(), BTreeMap::new())
    }

    /// Resolve the entire candidate before replacing any WIT, ABI or host files.
    pub fn sync_package(
        &self,
        check: bool,
        mut interfaces: BTreeMap<PathBuf, String>,
        mut outputs: BTreeMap<PathBuf, String>,
    ) -> Result<()> {
        if !check {
            crate::versions::ensure_development()?;
        }
        let events = events::collect()?;
        interfaces.insert("event.wit".into(), self.render(&events)?);
        for module in operations::MODULES {
            let (wit, _) = operations::generate(module, &operations::collect(module)?)?;
            interfaces.insert(format!("{module}.wit").into(), wit);
        }
        let mut files = self.inputs()?;
        for (name, contents) in interfaces {
            if name.file_name() != Some(name.as_os_str())
                || !name.extension().is_some_and(|e| e == "wit")
            {
                return Err(format!("invalid interface filename {}", name.display()).into());
            }
            outputs.insert(self.wit_dir().join(&name), contents.clone());
            files.insert(name, contents);
        }
        resolve_package(&files)?;
        let mut changes = Vec::new();
        for (path, contents) in outputs {
            if check {
                if fs::read(&path)? != contents.as_bytes() {
                    return Err(format!("v{} {} is stale", self.version, path.display()).into());
                }
            } else if let Some(tmp) = stage(&path, contents.as_bytes())? {
                changes.push((path, tmp));
            }
        }
        if check {
            if self.read_lock()?.len() != events.len() {
                return Err("event ABI lock is stale".into());
            }
        } else {
            let lock = Path::new(self.lock);
            let mut rollback = vec![(lock.to_owned(), Some(fs::read(lock)?))];
            for (path, _) in &changes {
                let old = match fs::read(path) {
                    Ok(bytes) => Some(bytes),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                    Err(e) => return Err(e.into()),
                };
                rollback.push((path.clone(), old));
            }
            self.resolve_and_update(&events)?;
            for (index, (path, tmp)) in changes.into_iter().enumerate() {
                if let Err(e) = tmp.persist(path) {
                    for (path, bytes) in &rollback[..=index] {
                        if let Some(bytes) = bytes {
                            write_changed(path, bytes)?
                        } else {
                            fs::remove_file(path)?
                        }
                    }
                    return Err(e.into());
                }
            }
        }
        Ok(())
    }

    fn inputs(&self) -> Result<BTreeMap<PathBuf, String>> {
        let mut files = BTreeMap::new();
        for file in fs::read_dir(self.wit_dir())? {
            let file = file?;
            let path = file.path();
            if path.extension().is_some_and(|ext| ext == "wit")
                && !path.ends_with("event.wit")
                && !path
                    .file_stem()
                    .is_some_and(|name| operations::MODULES.iter().any(|m| name == *m))
            {
                files.insert(file.file_name().into(), fs::read_to_string(path)?);
            }
        }
        Ok(files)
    }
}

fn resolve_package(files: &BTreeMap<PathBuf, String>) -> Result<wit_parser::Resolve> {
    let mut sources = wit_parser::SourceMap::new();
    for (name, contents) in files {
        sources.push(name, contents.as_str());
    }
    let group = sources.parse().map_err(|(_, e)| e)?;
    let mut resolve = wit_parser::Resolve::default();
    resolve.push_group(group)?;
    Ok(resolve)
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
    println!(
        "cargo::rerun-if-changed={}/contracts",
        env!("CARGO_MANIFEST_DIR")
    );
    println!(
        "cargo::rerun-if-changed={}/../../crates/pumpkin-plugin-wit",
        env!("CARGO_MANIFEST_DIR")
    );
    crate::versions::verify_frozen()?;
    println!("cargo::rerun-if-changed={}", operations::SOURCE);
    let events = events::collect()?;
    let modules = operations::MODULES
        .into_iter()
        .map(|name| Ok((name, operations::collect(name)?)))
        .collect::<Result<Vec<_>>>()?;
    if crate::versions::is_frozen()? {
        CURRENT.sync_events(true)?;
    }
    let mut files = CURRENT.inputs()?;
    let host = matches!(target, BindingTarget::Host);
    let stamp = out.join("api.sha256");
    let key = fingerprint(&(&events, &modules, host, &files, CURRENT.read_lock()?, &dir))?;
    let mut outputs = vec![
        out.join("event_bindings.rs"),
        out.join("wit_path.rs"),
        dir.join("event.wit"),
    ];
    for (name, _) in &modules {
        outputs.push(dir.join(format!("{name}.wit")));
        if host {
            outputs.push(out.join(format!("{name}.rs")));
        }
    }
    outputs.extend(files.keys().map(|p| dir.join(p)));
    for path in &outputs {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    if let Ok(saved) = fs::read_to_string(&stamp)
        && saved.starts_with(&key)
        && fs::read_dir(&dir)
            .is_ok_and(|entries| entries.count() == files.len() + modules.len() + 1)
        && let Ok(digest) = output_digest(&outputs)
        && saved == format!("{key}:{digest}")
    {
        return Ok(());
    }
    let (resolved, wit) = CURRENT.compile(&events)?;
    files.insert("event.wit".into(), wit);
    let mut glue = BTreeMap::new();
    for (name, ops) in modules {
        let (wit, rust) = operations::generate(name, &ops)?;
        files.insert(format!("{name}.wit").into(), wit);
        if host {
            glue.insert(out.join(format!("{name}.rs")), rust);
        }
    }
    let package = resolve_package(&files)?;
    let registrations = events::bindings::generate(target, &resolved, &package)?;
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
    let mut imports = String::new();
    if host {
        let (id, interface) = package
            .interfaces
            .iter()
            .find(|(_, i)| i.name.as_deref() == Some("datapack"))
            .ok_or("missing datapack interface")?;
        let prefix = package
            .id_of(id)
            .ok_or("missing datapack interface identity")?;
        for f in interface.functions.values().filter(|f| f.kind.is_async()) {
            imports.push_str(&format!(
                r#""{prefix}.{}": async | store | trappable,"#,
                f.name
            ));
        }
    }
    let bindings = format!(
        r#"macro_rules! plugin_bindgen {{
    ($($generator:ident)::+ {{ imports: {{ $($imports:tt)* }}, $($options:tt)* }}) => {{
        $($generator)::+!({{ path: {dir:?}, imports: {{ {imports} $($imports)* }}, $($options)* }});
    }};
    ($($generator:ident)::+ {{ $($options:tt)* }}) => {{
        $($generator)::+!({{ path: {dir:?}, $($options)* }});
    }};
}}
"#
    );
    write_changed(&out.join("event_bindings.rs"), registrations.as_bytes())?;
    write_changed(&out.join("wit_path.rs"), bindings.as_bytes())?;
    for (path, rust) in glue {
        write_changed(&path, rust.as_bytes())?;
    }
    write_changed(
        &stamp,
        format!("{key}:{}", output_digest(&outputs)?).as_bytes(),
    )?;
    Ok(())
}

// Hash the build script itself so a compiler or dependency change invalidates
// cached glue even when the parsed public signatures are identical.
fn fingerprint(inputs: &impl serde::Serialize) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(output_digest(&[env::current_exe()?])?);
    hash.update(serde_json::to_vec(inputs)?);
    Ok(hex::encode(hash.finalize()))
}

fn output_digest(paths: &[PathBuf]) -> io::Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut hash = Sha256::new();
    let mut buf = [0; 16384];
    for path in paths {
        let mut file = fs::File::open(path)?;
        hash.update(file.metadata()?.len().to_le_bytes());
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
    }
    Ok(hex::encode(hash.finalize()))
}

#[test]
fn templates_resolve_before_and_after_generation() -> Result<()> {
    let mut files = CURRENT.inputs()?;
    for name in ["event.wit", "uuid.wit", "datapack.wit"] {
        files.insert(
            name.into(),
            fs::read_to_string(CURRENT.wit_dir().join(name))?,
        );
    }
    // Keep the published interfaces for consumers of the generated members.
    for (name, template) in [
        ("event", CURRENT.prelude),
        ("datapack", operations::DATAPACK),
    ] {
        let source = template.replacen(
            &format!("interface {name} {{"),
            &format!("interface {name}-template {{"),
            1,
        );
        files.insert(format!("{name}-template.wit").into(), source);
    }
    resolve_package(&files)?;
    CURRENT.sync_events(true)
}
