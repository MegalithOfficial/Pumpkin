//! Manual contract lifecycle. A staged version is inert until the maintainer
//! switches the compiler and the runtime to that development contract.
use crate::{CURRENT, compat, events};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use wit_parser::Resolve;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "api check [VERSION] | draft VERSION | freeze MAJOR.MINOR | new MAJOR.MINOR | diff OLD NEW | plan OLD [INTERMEDIATE ...] NEW
freeze locks the current WIT, ABI order and event policy.
new stages a successor with migration.json containing its predecessor and empty rules. It does not publish or activate it.
draft lists unresolved migration decisions without writing files.
plan reads the migration.json in each successor's contract directory.
Event policy changes require an explicit adapter for the original event setter.";

const TEMPLATES: [&str; 3] = ["event.sha256", "prelude.wit.in", "plugin.wit.in"];

struct Layout {
    contracts: PathBuf,
    wit: PathBuf,
    bindings: compat::RustBindings,
}

fn layout() -> Layout {
    Layout {
        bindings: compat::RustBindings::default(),
        contracts: Path::new(env!("CARGO_MANIFEST_DIR")).join("contracts"),
        wit: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/pumpkin-plugin-wit"),
    }
}

pub(crate) const MIGRATIONS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../crates/pumpkin-wasm-host/src/runtime/migrations.rs"
);

fn host_bindings() -> Result<compat::RustBindings> {
    let mut bindings = compat::RustBindings::default();
    let file = syn::parse_file(&fs::read_to_string(MIGRATIONS)?)?;
    for item in file.items {
        if let syn::Item::Fn(f) = item
            && !matches!(f.vis, syn::Visibility::Inherited)
        {
            let name = f.sig.ident;
            bindings.adapters.insert(
                name.to_string(),
                syn::parse_quote!(crate::runtime::migrations::#name),
            );
        }
    }
    Ok(bindings)
}

pub(crate) fn legacy_inputs(label: &str) -> Result<Option<(String, String)>> {
    layout().legacy_inputs(label)
}

pub(crate) fn legacy_bindings(
    inputs: &(String, String),
    current: &Resolve,
    modules: &[crate::api::Interface],
) -> std::result::Result<proc_macro2::TokenStream, String> {
    let bindings = host_bindings().map_err(|e| e.to_string())?;
    let (old, routes) = legacy_plan(inputs, current, &bindings)?;
    compat::legacy::emit(
        &old,
        current,
        current,
        modules,
        &routes,
        &bindings,
        &mut BTreeMap::new(),
    )
}

// Only frozen predecessors reachable from the active contract can be loaded.
#[derive(Serialize)]
pub(crate) struct Track {
    label: String,
    pub(crate) legacy: Option<(String, String)>,
    migration: Option<Migration>,
    frozen_hash: Option<String>,
}

pub(crate) fn runtime_inputs() -> Result<Vec<Track>> {
    tracks_for(&layout(), CURRENT.version)
}

fn tracks_for(layout: &Layout, selected: &str) -> Result<Vec<Track>> {
    layout
        .chain(selected)?
        .into_iter()
        .map(|label| {
            let legacy = layout.legacy_inputs(&label)?;
            let migration = layout.migration(&label)?;
            let frozen_hash = if label == selected {
                None
            } else {
                let frozen: Frozen = serde_json::from_slice(&fs::read(
                    layout.contract(&label).join("frozen.json"),
                )?)?;
                Some(frozen.sha256)
            };
            Ok(Track {
                label,
                legacy,
                migration,
                frozen_hash,
            })
        })
        .collect()
}

pub(crate) fn runtime_bindings(
    tracks: &[Track],
    current: &Resolve,
    modules: &[crate::api::Interface],
) -> Result<(proc_macro2::TokenStream, proc_macro2::TokenStream)> {
    let mut layout = layout();
    layout.bindings = host_bindings()?;
    generate(&layout, tracks, current, modules)
}

fn generate(
    layout: &Layout,
    tracks: &[Track],
    current: &Resolve,
    modules: &[crate::api::Interface],
) -> Result<(proc_macro2::TokenStream, proc_macro2::TokenStream)> {
    use quote::quote;
    let bindings = &layout.bindings;
    let (active, previous) = tracks.split_last().ok_or("missing active world")?;
    let history = previous
        .iter()
        .map(|track| layout.resolve(&track.label))
        .collect::<Result<Vec<_>>>()?;
    // Wasmtime aliases stable package versions across minors. Two such
    // tracks would let a patch import resolve to the wrong adapter.
    for pair in tracks.windows(2) {
        let major = version(&pair[0].label)?.0;
        if major != 0 && major == version(&pair[1].label)?.0 {
            return Err("overlapping Wasmtime version tracks require separate linkers".into());
        }
    }
    let worlds = history.iter().chain([current]).collect::<Vec<_>>();
    let mut steps = Vec::new();
    for track in tracks.iter().skip(1) {
        let label = &track.label;
        let step = &track.migration;
        let step = step.as_ref().ok_or("missing migration")?;
        layout.check_event_policies(step, &layout.policies(label)?)?;
        steps.push(&step.rules);
    }
    let mut defs = BTreeMap::new();
    let mut imports = proc_macro2::TokenStream::new();
    let mut managers = proc_macro2::TokenStream::new();
    let mut register = proc_macro2::TokenStream::new();
    let mut add_managers = |name: syn::Ident, body: proc_macro2::TokenStream| {
        managers.extend(quote! {
            fn #name(linker:&mut Linker<PluginHostState>)->wasmtime::Result<()>{
                #body
                Ok(())
            }
        });
        register.extend(quote!(#name(linker)?;));
    };
    for (i, track) in tracks.iter().enumerate() {
        let legacy = &track.legacy;
        let world = worlds[i];
        let mut rules = steps[i..].iter().map(|r| (*r).clone()).collect::<Vec<_>>();
        for step in &mut rules {
            step.direct
                .retain(|v, _| !tracks[..i].iter().any(|t| &t.label == v));
        }
        let mut services = Vec::new();
        if i < previous.len() {
            let routes = compat::plan(&worlds[i..], &rules)?;
            imports.extend(compat::tracks::imports(
                world, current, &routes, bindings, &mut defs,
            )?);
            services.extend(routes.into_iter().filter(|r| r.receiver.is_some()));
        }
        if let Some(inputs) = legacy {
            let (old, mut routes) = legacy_plan(inputs, world, bindings)?;
            if !rules.is_empty() {
                let migration: Migration = serde_json::from_str(&inputs.1)?;
                rules.insert(0, migration.rules);
                let chain = std::iter::once(&old)
                    .chain(worlds[i..].iter().copied())
                    .collect::<Vec<_>>();
                // Imports already present on this track use its registration,
                // even if a later step renamed them or changed their arguments.
                let inherited = routes
                    .iter()
                    .filter(|r| compat::tracks::unchanged(r))
                    .map(|r| r.source.clone())
                    .collect::<BTreeSet<_>>();
                routes = compat::plan(&chain, &rules)?;
                routes.retain(|r| !inherited.contains(&r.source));
            }
            let body =
                compat::legacy::emit(&old, current, world, modules, &routes, bindings, &mut defs)?;
            add_managers(
                quote::format_ident!("patch_{}", track.label.replace('.', "_")),
                body,
            );
        }
        if !services.is_empty() {
            let body = compat::legacy::emit(
                world, current, world, modules, &services, bindings, &mut defs,
            )?;
            add_managers(
                quote::format_ident!("world_{}", track.label.replace('.', "_")),
                body,
            );
        }
    }
    let labels = tracks.iter().map(|track| &track.label);
    let label = &active.label;
    let version = current
        .packages
        .iter()
        .find(|(_, p)| p.name.namespace == "pumpkin" && p.name.name == "plugin")
        .and_then(|(_, p)| p.name.version.as_ref())
        .ok_or("missing plugin package version")?
        .to_string();
    if !version.starts_with(&format!("{label}.")) {
        return Err("active WIT package version mismatch".into());
    }
    let definitions = compat::types::declarations(defs);
    let runtime = quote! {
        #definitions
        const CURRENT_TRACK:&str=#label;
        const CURRENT_VERSION:&str=#version;
        const SUPPORTED_TRACKS:&[&str]=&[#(#labels),*];
        fn register_worlds(linker:&mut Linker<PluginHostState>)->wasmtime::Result<()>{
            crate::add_to_linker(linker)?;
            #imports
            Ok(())
        }
    };
    if !register.is_empty() {
        managers.extend(quote! {
            pub(super) fn add_to_linker(linker:&mut Linker<PluginHostState>)->wasmtime::Result<()>{
                #register
                Ok(())
            }
        });
    }
    Ok((runtime, managers))
}

fn legacy_plan(
    (history, metadata): &(String, String),
    current: &Resolve,
    bindings: &compat::RustBindings,
) -> std::result::Result<(Resolve, Vec<compat::Route>), String> {
    let mut old = Resolve::default();
    let package = old
        .push_str("legacy.wit", history)
        .map_err(|e| e.to_string())?;
    let migration: Migration = serde_json::from_str(metadata).map_err(|e| e.to_string())?;
    let name = &old.packages[package].name;
    if name.version.as_ref().map(ToString::to_string).as_ref() != Some(&migration.from) {
        return Err("legacy package version does not match migration".into());
    }
    let version = name.version.as_ref().ok_or("missing historical version")?;
    let active = current
        .packages
        .iter()
        .find(|(_, p)| p.name.namespace == name.namespace && p.name.name == name.name)
        .and_then(|(_, p)| p.name.version.as_ref())
        .ok_or("missing current package version")?;
    if (version.major, version.minor) != (active.major, active.minor)
        || version > active
        || version.pre != active.pre
    {
        return Err("incompatible Wasmtime version track requires a separate world adapter".into());
    }
    let routes = compat::plan(&[&old, current], &[migration.rules])?;
    let missing = routes
        .iter()
        .filter_map(|r| bindings.check_migration(r).err())
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(missing.join("\n"));
    }
    Ok((old, routes))
}

fn version(label: &str) -> Result<(u32, u32)> {
    let Some((major, minor)) = label.split_once('.') else {
        return Err(format!("expected MAJOR.MINOR, got {label}").into());
    };
    let pair = (major.parse()?, minor.parse()?);
    if format!("{}.{}", pair.0, pair.1) != label {
        return Err(format!("noncanonical version {label}").into());
    }
    Ok(pair)
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Frozen {
    sha256: String,
    events: serde_json::Value,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Migration {
    pub(crate) from: String,
    pub(crate) rules: compat::Rules,
}

impl Layout {
    fn frozen(&self) -> Result<BTreeMap<(u32, u32), String>> {
        let mut versions = BTreeMap::new();
        for entry in fs::read_dir(&self.contracts)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() || !entry.path().join("frozen.json").try_exists()? {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| "invalid contract name")?;
            let candidate = name
                .strip_prefix('v')
                .ok_or("invalid frozen contract")?
                .replace('_', ".");
            if self.contract(&candidate) != entry.path() {
                return Err(format!("invalid frozen directory {name}").into());
            }
            versions.insert(version(&candidate)?, candidate);
        }
        Ok(versions)
    }

    fn predecessor(&self, label: &str) -> Result<Option<String>> {
        let target = version(label)?;
        Ok(self
            .frozen()?
            .range(..target)
            .next_back()
            .map(|(_, name)| name.clone()))
    }

    fn migration(&self, label: &str) -> Result<Option<Migration>> {
        let previous = self.predecessor(label)?;
        let path = self.contract(label).join("migration.json");
        if previous.is_none() && !path.try_exists()? {
            return Ok(None);
        }
        let migration: Migration = serde_json::from_slice(
            &fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?,
        )?;
        if previous.as_deref() != Some(migration.from.as_str()) {
            return Err(format!(
                "{} must reference the preceding frozen version {previous:?}",
                path.display()
            )
            .into());
        }
        Ok(Some(migration))
    }

    fn policies(&self, label: &str) -> Result<serde_json::Value> {
        if label == CURRENT.version {
            return event_policy();
        }
        let source = if let Some(migration) = self.migration(label)?
            && !self.contract(label).join("frozen.json").try_exists()?
        {
            migration.from
        } else {
            label.to_owned()
        };
        let frozen: Frozen =
            serde_json::from_slice(&fs::read(self.contract(&source).join("frozen.json"))?)?;
        Ok(frozen.events)
    }

    fn diff(&self, from: &str, to: &str) -> Result<String> {
        let mut changes: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(&compat::compare(&self.resolve(from)?, &self.resolve(to)?)?)?;
        let old = self.policies(from)?;
        let new = self.policies(to)?;
        for name in old
            .as_object()
            .ok_or("invalid old policy")?
            .keys()
            .chain(new.as_object().ok_or("invalid new policy")?.keys())
        {
            if old[name] != new[name] {
                changes.insert(
                    format!("event-policy/{name}"),
                    serde_json::json!({"before":old[name],"after":new[name]}),
                );
            }
        }
        Ok(serde_json::to_string_pretty(&changes)?)
    }

    fn check_event_policies(
        &self,
        migration: &Migration,
        current: &serde_json::Value,
    ) -> Result<()> {
        let previous = self.policies(&migration.from)?;
        let current = current.as_object().ok_or("invalid new policy")?;
        let mut issues = Vec::new();
        // A setter's WIT signature does not describe cancellation, replacement or defaults.
        for (name, policy) in previous.as_object().ok_or("invalid old policy")? {
            let setter = format!("pumpkin:plugin/event/[method]event.set-{name}");
            if current.get(name) != Some(policy) && !migration.rules.adapters.contains_key(&setter)
            {
                issues.push(format!(
                    "{setter} requires an adapter for the changed event policy"
                ));
            }
        }
        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues.join("\n").into())
        }
    }

    fn chain(&self, label: &str) -> Result<Vec<String>> {
        let mut chain = vec![label.to_owned()];
        while let Some(version) = chain.last()
            && let Some(step) = self.migration(version)?
        {
            chain.push(step.from);
        }
        chain.reverse();
        Ok(chain)
    }

    fn plan(&self, labels: &[String]) -> Result<Vec<compat::Route>> {
        let mut issues = BTreeSet::new();
        let routes = self.analyze(labels, false, &mut issues)?;
        if issues.is_empty() {
            Ok(routes)
        } else {
            Err(issues.into_iter().collect::<Vec<_>>().join("\n").into())
        }
    }

    // A malformed file or predecessor link prevents analysis. Ordinary missing
    // decisions are accumulated so one draft can show all independent paths.
    fn analyze(
        &self,
        labels: &[String],
        check_bindings: bool,
        issues: &mut BTreeSet<String>,
    ) -> Result<Vec<compat::Route>> {
        let contracts = labels
            .iter()
            .map(|label| self.resolve(label))
            .collect::<Result<Vec<_>>>()?;
        let refs = contracts.iter().collect::<Vec<_>>();
        let mut rules = Vec::new();
        let earlier = self.chain(&labels[0])?;
        for pair in labels.windows(2) {
            let mut migration = self
                .migration(&pair[1])?
                .ok_or("missing adjacent migration")?;
            if migration.from != pair[0] {
                return Err(
                    format!("v{} follows v{}, not v{}", pair[1], migration.from, pair[0]).into(),
                );
            }
            if let Err(error) = self.check_event_policies(&migration, &self.policies(&pair[1])?) {
                issues.extend(error.to_string().lines().map(str::to_owned));
            }
            migration
                .rules
                .direct
                .retain(|v, _| !earlier[..earlier.len() - 1].contains(v));
            if check_bindings {
                let rules = &migration.rules;
                for (source, name) in rules.adapters.iter().chain(rules.direct.values().flatten()) {
                    if !self.bindings.adapters.contains_key(name) {
                        issues.insert(format!("{source}: missing adapter {name}"));
                    }
                }
            }
            rules.push(migration.rules);
        }
        let mut requested = Vec::new();
        for start in 0..rules.len() {
            match compat::plan(&refs[start..], &rules[start..]) {
                Ok(routes) => {
                    if check_bindings {
                        for route in &routes {
                            if let Err(error) = self.bindings.check_migration(route) {
                                issues.insert(error);
                            }
                        }
                    }
                    if start == 0 {
                        requested = routes;
                    }
                }
                Err(error) => issues.extend(error.lines().map(str::to_owned)),
            }
            if !check_bindings {
                break;
            }
            for step in &mut rules[start + 1..] {
                step.direct.remove(&labels[start]);
            }
        }
        Ok(requested)
    }

    fn draft(&self, label: &str) -> Result<String> {
        let chain = self.chain(label)?;
        if let Some(inputs) = self.legacy_inputs(label)? {
            legacy_plan(&inputs, &self.resolve(label)?, &self.bindings)?;
        }
        let mut issues = BTreeSet::new();
        self.analyze(&chain, true, &mut issues)?;
        if issues.is_empty() {
            let tracks = tracks_for(self, label)?;
            let current = self.resolve(label)?;
            if tracks.len() > 1 || tracks.iter().any(|track| track.legacy.is_some()) {
                let modules = crate::api::collect(Path::new(crate::api::SOURCE))?;
                if let Err(error) = generate(self, &tracks, &current, &modules) {
                    issues.insert(error.to_string());
                }
            }
        }
        Ok(issues.into_iter().collect::<Vec<_>>().join("\n"))
    }

    fn check(&self, label: &str) -> Result<()> {
        let draft = self.draft(label)?;
        if draft.is_empty() {
            Ok(())
        } else {
            Err(draft.into())
        }
    }

    fn legacy_inputs(&self, label: &str) -> Result<Option<(String, String)>> {
        let dir = self.contract(label);
        let wit = dir.join("legacy.wit");
        let rules = dir.join("legacy.json");
        match (wit.try_exists()?, rules.try_exists()?) {
            (false, false) => Ok(None),
            (true, true) => Ok(Some((fs::read_to_string(wit)?, fs::read_to_string(rules)?))),
            _ => {
                Err(format!("v{label} requires both legacy.wit and legacy.json or neither").into())
            }
        }
    }

    fn contract(&self, label: &str) -> PathBuf {
        self.contracts.join(format!("v{}", label.replace('.', "_")))
    }

    fn package(&self, label: &str) -> PathBuf {
        self.wit.join(format!("v{label}"))
    }

    fn resolve(&self, label: &str) -> Result<Resolve> {
        let (major, minor) = version(label)?;
        let mut r = Resolve::default();
        let (id, _) = r.push_dir(self.package(label))?;
        let name = &r.packages[id].name;
        if name.namespace != "pumpkin"
            || name.name != "plugin"
            || !name
                .version
                .as_ref()
                .is_some_and(|v| v.major == u64::from(major) && v.minor == u64::from(minor))
        {
            return Err(format!("expected pumpkin:plugin@{label}.x, got {name}").into());
        }
        Ok(r)
    }

    fn files(&self, label: &str) -> Result<BTreeMap<String, String>> {
        let mut files = BTreeMap::new();
        for entry in fs::read_dir(self.package(label))? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| "non-UTF8 WIT filename")?;
            if name.ends_with(".wit") {
                files.insert(
                    name,
                    fs::read_to_string(entry.path())?.replace("\r\n", "\n"),
                );
            } else if entry.path().is_dir() {
                return Err(format!("unsupported nested WIT package: {name}").into());
            }
        }
        Ok(files)
    }

    fn hash(&self, label: &str, events: &serde_json::Value) -> Result<String> {
        let mut files = self.files(label)?;
        let contract = self.contract(label);
        if let Some((wit, rules)) = self.legacy_inputs(label)? {
            files.insert("legacy.wit".into(), wit.replace("\r\n", "\n"));
            files.insert("legacy.json".into(), rules.replace("\r\n", "\n"));
        }
        for file in ["abi.lock", "abi.prefix", "migration.json"]
            .into_iter()
            .chain(TEMPLATES)
        {
            let path = contract.join(file);
            if file != "migration.json" || path.try_exists()? {
                files.insert(
                    file.to_owned(),
                    fs::read_to_string(path)?.replace("\r\n", "\n"),
                );
            }
        }
        let mut events = events.clone();
        events.sort_all_objects();
        Ok(hex::encode(Sha256::digest(serde_json::to_vec(&(
            label, events, files,
        ))?)))
    }

    fn verify(&self) -> Result<()> {
        for label in self.frozen()?.into_values() {
            let marker = self.contract(&label).join("frozen.json");
            let frozen: Frozen = serde_json::from_slice(&fs::read(marker)?)?;
            self.migration(&label)?;
            if frozen.sha256 != self.hash(&label, &frozen.events)?
                || (label == CURRENT.version && frozen.events != event_policy()?)
            {
                return Err(format!("frozen v{label} WIT, ABI or policy changed").into());
            }
        }
        Ok(())
    }

    fn freeze(&self, label: &str, events: serde_json::Value) -> Result<()> {
        self.resolve(label)?;
        let contract = self.contract(label);
        if let Some(migration) = self.migration(label)? {
            self.check_event_policies(&migration, &events)?;
        }
        self.check(label)?;
        let sha256 = self.hash(label, &events)?;
        let mut file = tempfile::NamedTempFile::new_in(&contract)?;
        serde_json::to_writer_pretty(&mut file, &Frozen { sha256, events })?;
        writeln!(file)?;
        file.persist_noclobber(contract.join("frozen.json"))?;
        Ok(())
    }

    fn stage(&self, from: &str, to: &str) -> Result<()> {
        if version(to)? <= version(from)?
            || self.predecessor(to)?.as_deref() != Some(from)
            || !self.contract(from).join("frozen.json").try_exists()?
        {
            return Err(format!("freeze v{from} first and choose a newer MAJOR.MINOR").into());
        }
        self.verify()?;
        let contract = self.contract(to);
        let package = self.package(to);
        if contract.try_exists()? || package.try_exists()? {
            return Err(format!("v{to} already exists").into());
        }
        let wit = tempfile::tempdir_in(&self.wit)?;
        let metadata = tempfile::tempdir_in(&self.contracts)?;
        let old = self.resolve(from)?;
        let package_name = old
            .packages
            .iter()
            .find_map(|(_, p)| {
                (p.name.namespace == "pumpkin" && p.name.name == "plugin")
                    .then(|| p.name.to_string())
            })
            .ok_or("missing plugin package")?;
        let old_header = format!("package {package_name};");
        let new_header = format!("package pumpkin:plugin@{to}.0;");
        let rewrite = |src: &str| {
            let mut result = String::new();
            for line in src.split_inclusive('\n') {
                if line.trim() == old_header {
                    result.push_str(&line.replace(&old_header, &new_header));
                } else {
                    result.push_str(line);
                }
            }
            result
        };
        for (file, src) in self.files(from)? {
            fs::write(wit.path().join(file), rewrite(&src))?;
        }
        for file in TEMPLATES {
            let src = fs::read_to_string(self.contract(from).join(file))?;
            fs::write(metadata.path().join(file), rewrite(&src))?;
        }
        let mut candidate = Resolve::default();
        let (id, _) = candidate.push_dir(wit.path())?;
        if candidate.packages[id].name.to_string() != format!("pumpkin:plugin@{to}.0")
            || compat::compare(&old, &candidate)? != "{}"
        {
            return Err("failed to derive an identical initial contract".into());
        }
        let lock = fs::read(self.contract(from).join("abi.lock"))?;
        let entries: Vec<serde_json::Value> = serde_json::from_slice(&lock)?;
        let prefix = serde_json::json!({"entries":entries.len(),"sha256":hex::encode(Sha256::digest(serde_json::to_vec(&entries)?))});
        fs::write(metadata.path().join("abi.lock"), lock)?;
        fs::write(metadata.path().join("abi.prefix"), format!("{prefix:#}\n"))?;
        let migration = Migration {
            from: from.into(),
            rules: compat::Rules::default(),
        };
        fs::write(
            metadata.path().join("migration.json"),
            format!("{}\n", serde_json::to_string_pretty(&migration)?),
        )?;
        fs::rename(wit.path(), &package)?;
        if let Err(error) = fs::rename(metadata.path(), &contract) {
            fs::rename(package, wit.path())?;
            return Err(error.into());
        }
        Ok(())
    }
}

pub fn verify_frozen() -> Result<()> {
    layout().verify()
}

pub fn is_frozen() -> std::result::Result<bool, String> {
    layout()
        .contract(CURRENT.version)
        .join("frozen.json")
        .try_exists()
        .map_err(|e| e.to_string())
}

pub fn ensure_development() -> std::result::Result<(), String> {
    if is_frozen()? {
        return Err(format!("v{} is frozen", CURRENT.version));
    }
    Ok(())
}

fn event_policy() -> Result<serde_json::Value> {
    let events = events::collect()?;
    let mut policies = BTreeMap::new();
    for event in CURRENT.resolve(&events)? {
        let writable = event
            .fields
            .iter()
            .filter(|f| f.writable)
            .map(|f| &f.name)
            .collect::<Vec<_>>();
        policies.insert(
            event.case,
            serde_json::json!({
                "cancellable":event.core.cancellable,
                "replace":matches!(event.core.writeback,events::Writeback::Replace),
                "writable":writable,
                "defaults":event.defaults,
            }),
        );
    }
    Ok(serde_json::to_value(policies)?)
}

pub fn run(args: &[String]) -> Result<()> {
    let mut layout = layout();
    layout.bindings = host_bindings()?;
    layout.verify()?;
    match args {
        [] => println!("{USAGE}"),
        [cmd] if cmd == "help" || cmd == "--help" => println!("{USAGE}"),
        [cmd] if cmd == "check" => {
            CURRENT.sync_events(true)?;
            layout.check(CURRENT.version)?;
        }
        [cmd, label] if cmd == "draft" || cmd == "check" => {
            if label == CURRENT.version {
                CURRENT.sync_events(true)?;
            }
            if cmd == "draft" {
                let draft = layout.draft(label)?;
                if !draft.is_empty() {
                    println!("{draft}");
                }
            } else {
                layout.check(label)?;
            }
        }
        [cmd, label] if cmd == "freeze" && label == CURRENT.version => {
            ensure_development()?;
            CURRENT.sync_events(true)?;
            layout.freeze(label, event_policy()?)?;
        }
        [cmd, to] if cmd == "new" => layout.stage(CURRENT.version, to)?,
        [cmd, from, to] if cmd == "diff" => println!("{}", layout.diff(from, to)?),
        [cmd, labels @ ..] if cmd == "plan" && labels.len() >= 2 => {
            let plan = layout.plan(labels)?;
            layout.check(labels.last().ok_or("missing destination")?)?;
            println!("{}", serde_json::to_string_pretty(&plan)?);
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_and_check_use_the_same_frozen_history() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut scratch = Layout {
            bindings: compat::RustBindings::default(),
            wit: dir.path().join("wit"),
            contracts: dir.path().join("contracts"),
        };
        let path = "pumpkin:plugin/chat/send";
        for adapter in ["from_text", "from_number", "direct_text"] {
            scratch
                .bindings
                .adapters
                .insert(adapter.into(), syn::parse_quote!(host::convert));
        }
        for (label, kind) in [("0.5", "string"), ("0.6", "u32"), ("0.7", "bool")] {
            fs::create_dir_all(scratch.package(label))?;
            fs::create_dir_all(scratch.contract(label))?;
            fs::write(
                scratch.package(label).join("plugin.wit"),
                format!(
                    "package pumpkin:plugin@{label}.0; interface chat {{ send: func(value:{kind}); }} world plugin {{ import chat; }}"
                ),
            )?;
            for file in ["abi.lock", "abi.prefix"].into_iter().chain(TEMPLATES) {
                fs::write(scratch.contract(label).join(file), "")?;
            }
        }
        scratch.freeze("0.5", serde_json::json!({}))?;
        let first = scratch.contract("0.6").join("migration.json");
        let previous =
            serde_json::json!({"from":"0.5","rules":{"adapters":{(path):"from_text"}}}).to_string();
        fs::write(&first, &previous)?;
        scratch.freeze("0.6", serde_json::json!({}))?;
        let current = scratch.contract("0.7").join("migration.json");
        let mut metadata =
            serde_json::json!({"from":"0.6","rules":{"adapters":{(path):"from_number"}}});
        fs::write(&current, metadata.to_string())?;
        let draft = scratch.draft("0.7")?;
        assert!(draft.contains("rules.direct"));
        assert_eq!(draft, scratch.draft("0.7")?);
        assert_eq!(fs::read_to_string(&current)?, metadata.to_string());
        scratch.bindings.adapters.remove("from_number");
        let incomplete = scratch.draft("0.7")?;
        assert!(incomplete.contains("missing adapter from_number"));
        assert!(incomplete.contains("rules.direct"));
        scratch
            .bindings
            .adapters
            .insert("from_number".into(), syn::parse_quote!(host::convert));
        metadata["rules"]["direct"] = serde_json::json!({"0.5":{(path):"direct_text"}});
        fs::write(&current, metadata.to_string())?;
        let staged = scratch.package("0.7").join("plugin.wit");
        let original = fs::read_to_string(&staged)?;
        fs::write(
            &staged,
            original.replace("import chat;", "import chat; export start: func();"),
        )?;
        assert!(scratch.draft("0.7")?.contains("callback"));
        assert!(scratch.check("0.7").is_err());
        fs::write(&staged, original)?;
        scratch.check("0.7")?;
        let routes = scratch.plan(&["0.6".into(), "0.7".into()])?;
        assert_eq!(routes[0].adapter.as_deref(), Some("from_number"));
        assert_eq!(fs::read_to_string(first)?, previous);
        scratch.verify()?;
        fs::write(&current, "{")?;
        assert!(scratch.draft("0.7").is_err());
        Ok(())
    }

    #[test]
    fn stage_from_frozen_package_without_mutating_it() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut scratch = Layout {
            bindings: compat::RustBindings::default(),
            wit: dir.path().join("wit"),
            contracts: dir.path().join("contracts"),
        };
        let from = CURRENT.version;
        let (major, minor) = version(from)?;
        let to = format!("{major}.{}", minor + 1);
        fs::create_dir_all(scratch.package(from))?;
        fs::create_dir_all(scratch.contract(from))?;
        for (name, contents) in layout().files(from)? {
            fs::write(scratch.package(from).join(name), contents)?;
        }
        for file in ["abi.lock", "abi.prefix"].into_iter().chain(TEMPLATES) {
            fs::copy(
                layout().contract(from).join(file),
                scratch.contract(from).join(file),
            )?;
        }
        assert!(scratch.stage(from, &to).is_err());
        let history = scratch.contract(from).join("legacy.wit");
        fs::write(&history, format!("package pumpkin:plugin@{from}.0;"))?;
        assert!(scratch.freeze(from, event_policy()?).is_err());
        let rules = scratch.contract(from).join("legacy.json");
        fs::write(&rules, "{}")?;
        assert!(scratch.check(from).is_err());
        fs::write(
            &rules,
            serde_json::json!({"from":format!("{from}.0"), "rules":{}}).to_string(),
        )?;
        scratch.freeze(from, event_policy()?)?;
        fs::write(&history, "modified contract")?;
        assert!(scratch.verify().is_err());
        fs::write(&history, format!("package pumpkin:plugin@{from}.0;"))?;
        assert!(scratch.freeze(from, serde_json::Value::Null).is_err());
        scratch.stage(from, &to)?;
        assert!(scratch.legacy_inputs(&to)?.is_none());
        let partial = scratch.contract(&to).join("legacy.json");
        fs::write(&partial, "{}")?;
        assert!(
            scratch
                .legacy_inputs(&to)
                .unwrap_err()
                .to_string()
                .contains("legacy.wit")
        );
        fs::remove_file(partial)?;
        scratch.check(&to)?;
        assert_eq!(scratch.diff(from, &to)?, "{}");
        assert!(
            fs::read_to_string(scratch.contract(&to).join("plugin.wit.in"))?
                .contains(&format!("package pumpkin:plugin@{to}.0;"))
        );
        let after = format!("{major}.{}", minor + 2);
        let mut changed = event_policy()?;
        changed["player-join"]["writable"] = serde_json::json!([]);
        let setter = "pumpkin:plugin/event/[method]event.set-player-join";
        let error = scratch.freeze(&to, changed.clone()).unwrap_err();
        assert!(error.to_string().contains(setter));
        let mut migration = scratch.migration(&to)?.ok_or("missing migration")?;
        migration
            .rules
            .adapters
            .insert(setter.into(), "legacy_join".into());
        fs::write(
            scratch.contract(&to).join("migration.json"),
            serde_json::to_vec(&migration)?,
        )?;
        let error = scratch.freeze(&to, changed.clone()).unwrap_err();
        assert!(error.to_string().contains("missing adapter legacy_join"));
        scratch
            .bindings
            .adapters
            .insert("legacy_join".into(), syn::parse_quote!(host::legacy_join));
        scratch.freeze(&to, changed)?;
        let routes = scratch.plan(&[from.into(), to.clone()])?;
        assert!(
            routes
                .iter()
                .any(|route| route.source == setter
                    && route.adapter.as_deref() == Some("legacy_join"))
        );
        assert!(
            scratch
                .diff(from, &to)?
                .contains("event-policy/player-join")
        );
        assert!(scratch.stage(from, &after).is_err());
        let step = scratch.contract(&after);
        fs::create_dir_all(&step)?;
        fs::write(
            step.join("migration.json"),
            serde_json::to_vec(&Migration {
                from: from.to_string(),
                rules: compat::Rules::default(),
            })?,
        )?;
        assert!(scratch.migration(&after).is_err());
        assert!(scratch.stage(from, &to).is_err());
        scratch.verify()?;
        fs::write(scratch.package(from).join("event.wit"), "// drift")?;
        assert!(scratch.verify().is_err());
        Ok(())
    }
}
