//! Generate the event interface without using the previous output as input.
use super::ResolvedEvent;
use std::fmt::Write;
use wit_encoder::Ident;

fn docs(out: &mut String, indent: &str, text: Option<&str>) {
    if let Some(text) = text {
        for line in text.lines() {
            write!(out, "{indent}///").unwrap();
            if !line.is_empty() {
                out.push(' ');
                out.push_str(line);
            }
            out.push('\n');
        }
    }
}

fn record(out: &mut String, event: &ResolvedEvent<'_>) {
    docs(out, "    ", event.core.docs.as_deref());
    writeln!(out, "    record {} {{", event.record).unwrap();
    for (index, field) in event.fields.iter().enumerate() {
        docs(out, "        ", field.docs);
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
    let mut out = prefix.to_owned();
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
