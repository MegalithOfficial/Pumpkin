//! Generate the event interface without using the previous output as input.
use super::ResolvedEvent;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use wit_encoder::{Ident, Type};

fn named_types<'a>(ty: &'a Type, out: &mut BTreeSet<&'a str>) {
    match ty {
        Type::Named(name) | Type::Borrow(name) => {
            out.insert(name.raw_name());
        }
        Type::Option(inner) | Type::List(inner) | Type::FixedLengthList(inner, _) => {
            named_types(inner, out);
        }
        Type::Tuple(tuple) => tuple.types().iter().for_each(|ty| named_types(ty, out)),
        _ => {}
    }
}

/// `use` lines for the registered host types that event fields reference.
fn registered_uses(events: &[ResolvedEvent<'_>]) -> Result<String, String> {
    let mut owners = BTreeMap::<&str, &str>::new();
    for (owner, name) in crate::api::import_targets()?.values() {
        if owner != "event"
            && let Some(other) = owners.insert(name, owner)
            && other != owner
        {
            return Err(format!("{name} is registered in both {other} and {owner}"));
        }
    }
    let mut referenced = BTreeSet::new();
    for field in events.iter().flat_map(|event| &event.fields) {
        named_types(&field.ty, &mut referenced);
    }
    let mut uses = BTreeMap::<&str, Vec<&str>>::new();
    for (name, owner) in owners {
        if referenced.contains(name) {
            uses.entry(owner).or_default().push(name);
        }
    }
    let mut out = String::new();
    for (owner, names) in uses {
        let names = names.iter().map(|name| Ident::new(*name).to_string());
        writeln!(
            out,
            "    use {}.{{{}}};",
            Ident::new(owner),
            names.collect::<Vec<_>>().join(", ")
        )
        .unwrap();
    }
    Ok(out)
}

fn record(out: &mut String, event: &ResolvedEvent<'_>) {
    crate::write_docs(out, "    ", event.core.docs.as_deref());
    writeln!(out, "    record {} {{", event.record).unwrap();
    for (index, field) in event.fields.iter().enumerate() {
        crate::write_docs(out, "        ", field.docs);
        let name = Ident::new(field.name.clone());
        write!(out, "        {name}: {}", field.ty).unwrap();
        if index + 1 < event.fields.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("    }\n");
}

pub(super) fn render(
    prelude: &str,
    events: &[ResolvedEvent<'_>],
    methods: &[&ResolvedEvent<'_>],
) -> Result<String, String> {
    // Imports and non-event helper types have no Rust event declaration.
    let (prefix, suffix) = crate::template_parts(prelude)?;
    let header = "interface event {\n";
    let Some(start) = prefix.find(header).map(|index| index + header.len()) else {
        return Err("event prelude has no interface header".into());
    };
    let mut out = prefix[..start].to_owned();
    out.push_str(&registered_uses(events)?);
    out.push_str(&prefix[start..]);
    for (i, event) in events.iter().enumerate() {
        if i != 0 {
            out.push('\n');
        }
        record(&mut out, event);
    }
    out.push_str("\n    enum event-type {\n");
    for event in events {
        writeln!(out, "        {},", Ident::new(event.case.clone())).unwrap();
    }
    out.push_str("    }\n\n    resource event {\n");
    for (i, event) in methods.iter().enumerate() {
        if i != 0 {
            out.push('\n');
        }
        let case = &event.case;
        let ty = &event.record;
        writeln!(out, "        get-{case}: func() -> result<{ty}>;").unwrap();
        writeln!(out, "        set-{case}: func(data: {ty}) -> result;").unwrap();
    }
    out.push_str("    }\n");
    out.push_str(suffix);
    Ok(out)
}
