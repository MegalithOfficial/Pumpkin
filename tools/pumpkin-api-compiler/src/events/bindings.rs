//! Emit registrations only. The host owns dispatch, resource lifetime and mutation.
use super::ResolvedEvent;
use heck::{ToSnakeCase, ToUpperCamelCase};
use std::fmt::Write;
use wit_bindgen_core::Types;

pub(crate) fn host(events: &[ResolvedEvent<'_>]) -> String {
    let mut out = String::from("host_events! {\n");
    for event in events {
        let variant = event.case.to_upper_camel_case();
        let method = event.case.to_snake_case();
        writeln!(
            out,
            "    {variant} => {}, get_{method}, set_{method};",
            event.core.path
        )
        .unwrap();
    }
    out.push_str("}\n");
    out
}

pub(crate) fn sdk(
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
    let mut by_value = String::new();
    let mut by_ref = String::new();
    for event in events {
        let id = interface
            .types
            .get(&event.record)
            .ok_or_else(|| format!("missing event record {}", event.record))?;
        let info = types.get(*id);
        // wit-bindgen borrows heap data unless the call transfers an owned handle.
        if info.has_borrow_handle {
            return Err(format!(
                "{} requires a borrowed event lifetime",
                event.record
            ));
        }
        let group = if info.has_list && !info.has_own_handle {
            &mut by_ref
        } else {
            &mut by_value
        };
        let record = event.record.to_upper_camel_case();
        let variant = event.case.to_upper_camel_case();
        let method = event.case.to_snake_case();
        writeln!(
            group,
            "        {record} => {variant}, get_{method}, set_{method};"
        )
        .unwrap();
    }
    Ok(format!(
        "event_kinds! {{\n    by_value {{\n{by_value}    }}\n    by_ref {{\n{by_ref}    }}\n}}\n"
    ))
}
