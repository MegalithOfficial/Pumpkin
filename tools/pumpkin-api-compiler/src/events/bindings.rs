//! Derive SDK parameter modes and host cleanup fields from the same WIT ownership graph.
use super::ResolvedEvent;
use crate::BindingTarget;
use heck::{ToSnakeCase, ToUpperCamelCase};
use std::fmt::Write;
use wit_bindgen_core::Types;
use wit_parser::TypeDefKind;

pub(crate) fn generate(
    target: BindingTarget,
    events: &[ResolvedEvent<'_>],
    package: &wit_parser::Resolve,
) -> Result<String, String> {
    let interface = package
        .interfaces
        .iter()
        .find_map(|(_, i)| (i.name.as_deref() == Some("event")).then_some(i))
        .ok_or("missing event interface")?;
    let mut types = Types::default();
    types.analyze(package);
    let mut host = String::new();
    let mut conversions = String::new();
    let mut by_value = String::new();
    let mut by_ref = String::new();
    for event in events {
        let id = interface
            .types
            .get(&event.record)
            .ok_or_else(|| format!("missing event record {}", event.record))?;
        let info = types.get(*id);
        if info.has_borrow_handle {
            return Err(format!(
                "{} requires a borrowed event lifetime",
                event.record
            ));
        }
        let record = event.record.to_upper_camel_case();
        let variant = event.case.to_upper_camel_case();
        let method = event.case.to_snake_case();
        if let BindingTarget::Host = target {
            let TypeDefKind::Record(def) = &package.types[*id].kind else {
                return Err(format!("{} is not a record", event.record));
            };
            // Keep declaration order even when only some fields need cleanup.
            let owned = def
                .fields
                .iter()
                .filter(|field| types.type_info(package, &field.ty).has_own_handle)
                .map(|field| field.name.to_snake_case())
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                host,
                "    {variant} => {}, get_{method}, set_{method}, {record} {{ {owned} }};",
                event.core.path
            )
            .unwrap();
            if let Some(implementation) = super::conversion::generate(event)? {
                writeln!(conversions, "{implementation}").unwrap();
            }
            continue;
        }
        // wit-bindgen borrows heap data unless the call transfers an owned handle.
        let group = if info.has_list && !info.has_own_handle {
            &mut by_ref
        } else {
            &mut by_value
        };
        writeln!(
            group,
            "        {record} => {variant}, get_{method}, set_{method};"
        )
        .unwrap();
    }
    if let BindingTarget::Host = target {
        return Ok(format!("host_events! {{\n{host}}}\n{conversions}"));
    }
    Ok(format!(
        "event_kinds! {{\n    by_value {{\n{by_value}    }}\n    by_ref {{\n{by_ref}    }}\n}}\n"
    ))
}
