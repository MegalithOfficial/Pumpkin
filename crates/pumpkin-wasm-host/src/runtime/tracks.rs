use wasm_encoder::{Component, ComponentExportSection, ComponentExternName, RawSection};
use wasmparser::{Parser, Payload};

pub fn track(version: &str) -> Option<&str> {
    let (track, patch) = version.rsplit_once('.')?;
    (patch.parse::<u64>().is_ok() && (patch == "0" || !patch.starts_with(['0', '+'])))
        .then_some(track)
}

// Wasmtime bindgen resolves exported interfaces by their exact package names.
// The compiler has checked callback signatures. Keep imports, type ascriptions,
// nested components and executable code intact, and hash the resulting bytes.
pub(super) fn adapt_exports(bytes: &[u8], version: &str) -> wasmtime::Result<Vec<u8>> {
    let mut component = Component::new();
    let mut depth = 0usize;
    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload.map_err(|e| wasmtime::Error::msg(e.to_string()))?;
        if depth == 0 {
            if let Payload::ComponentExportSection(exports) = payload {
                let mut section = ComponentExportSection::new();
                for export in exports {
                    let export = export.map_err(|e| wasmtime::Error::msg(e.to_string()))?;
                    let mut name = ComponentExternName::from(export.name);
                    if name.name.starts_with("pumpkin:plugin/")
                        && let Some((interface, _)) = name.name.split_once('@')
                    {
                        name.name = format!("{interface}@{version}").into();
                        name.version_suffix = None;
                    }
                    section.export(
                        name,
                        export.kind.into(),
                        export.index,
                        export.ty.map(Into::into),
                    );
                }
                component.section(&section);
                continue;
            }
            if let Some((id, range)) = payload.as_section() {
                let data = bytes
                    .get(range.start as usize..range.end as usize)
                    .ok_or_else(|| wasmtime::Error::msg("invalid component section"))?;
                component.section(&RawSection { id, data });
            }
        }
        match payload {
            Payload::ModuleSection { .. } | Payload::ComponentSection { .. } => depth += 1,
            Payload::End(_) => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(component.finish())
}
