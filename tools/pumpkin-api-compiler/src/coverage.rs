//! Static evidence for event review. A dispatch site does not prove runtime
//! reachability, cancellation semantics or that a plugin's changes take effect.
use crate::{CURRENT, events};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::Path,
};
use syn::{
    Expr, Item, Stmt, UseTree,
    visit::{self, Visit},
};

#[derive(Default, Serialize)]
struct Evidence {
    case: String,
    #[serde(skip)]
    helpers: BTreeSet<String>,
    #[serde(skip)]
    calls: BTreeMap<String, BTreeSet<String>>,
    dispatch: BTreeSet<String>,
    returned_fields_used: BTreeSet<String>,
    construction: BTreeSet<String>,
    macro_references: BTreeSet<String>,
    test_references: BTreeSet<String>,
}

type Inventory = BTreeMap<String, Evidence>;

/// Resolve the definitions and collect source locations, optionally rejecting new gaps.
pub fn report(check: bool) -> Result<String, String> {
    let events = events::collect()?;
    let mut inventory = Inventory::new();
    for event in CURRENT.resolve(&events)? {
        let name = event.core.path.rsplit("::").next().unwrap_or_default();
        inventory.insert(
            name.to_owned(),
            Evidence {
                case: event.case,
                ..Evidence::default()
            },
        );
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/pumpkin-core/src");
    scan(&root, Path::new("lib.rs"), false, &mut inventory)?;
    // Event-owned helpers such as ChunkSend::filter need both a fire and a caller.
    for entry in inventory.values_mut() {
        for helper in &entry.helpers {
            if let Some(sites) = entry.calls.get(helper) {
                entry.dispatch.extend(sites.iter().cloned());
            }
        }
    }
    if check {
        let previous: BTreeSet<_> = include_str!("../contracts/dispatch-gaps.txt")
            .lines()
            .collect();
        let missing: BTreeSet<_> = inventory
            .iter()
            .filter(|(_, evidence)| evidence.dispatch.is_empty())
            .map(|(name, _)| name.as_str())
            .collect();
        if missing != previous {
            return Err(format!(
                "review event dispatch gaps: new {:?}, resolved {:?}",
                &missing - &previous,
                &previous - &missing
            ));
        }
    }
    serde_json::to_string_pretty(&inventory).map_err(|e| e.to_string())
}

fn requires_test(meta: &syn::Meta) -> bool {
    match meta {
        syn::Meta::Path(path) => path.is_ident("test"),
        syn::Meta::List(list) if list.path.is_ident("all") || list.path.is_ident("any") => {
            let Ok(args) = list.parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            ) else {
                return false;
            };
            if list.path.is_ident("all") {
                args.iter().any(requires_test)
            } else {
                !args.is_empty() && args.iter().all(requires_test)
            }
        }
        _ => false,
    }
}

fn test_only(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path()
            .segments
            .last()
            .is_some_and(|s| s.ident == "test")
            || attr.path().is_ident("cfg")
                && attr
                    .parse_args::<syn::Meta>()
                    .is_ok_and(|meta| requires_test(&meta))
    })
}

fn scan(root: &Path, file: &Path, test: bool, inventory: &mut Inventory) -> Result<(), String> {
    let text =
        fs::read_to_string(root.join(file)).map_err(|e| format!("{}: {e}", file.display()))?;
    let source = syn::parse_file(&text).map_err(|e| format!("{}: {e}", file.display()))?;
    let dir = if file.ends_with("lib.rs") || file.ends_with("mod.rs") {
        file.parent().unwrap_or(Path::new("")).to_owned()
    } else {
        file.with_extension("")
    };
    let mut scanner = Scanner {
        inventory,
        file: file.to_string_lossy().replace('\\', "/"),
        test,
        scope: Scope::default(),
    };
    scanner.items(&source.items);
    scan_modules(root, &dir, &source.items, test, inventory)
}

fn scan_modules(
    root: &Path,
    dir: &Path,
    items: &[Item],
    test: bool,
    inventory: &mut Inventory,
) -> Result<(), String> {
    for item in items {
        let Item::Mod(module) = item else { continue };
        let child = dir.join(module.ident.to_string().trim_start_matches("r#"));
        let test = test || test_only(&module.attrs);
        if let Some((_, items)) = &module.content {
            scan_modules(root, &child, items, test, inventory)?;
        } else {
            let module_file = if root.join(&child).join("mod.rs").exists() {
                child.join("mod.rs")
            } else {
                child.with_extension("rs")
            };
            scan(root, &module_file, test, inventory)?;
        }
    }
    Ok(())
}

#[derive(Clone, Default)]
struct Scope {
    aliases: HashMap<String, String>,
    locals: HashMap<String, (String, bool)>,
    function: String,
}

impl Scope {
    fn import(&mut self, tree: &UseTree) {
        match tree {
            UseTree::Group(group) => {
                for item in &group.items {
                    self.import(item);
                }
            }
            UseTree::Path(path) => self.import(&path.tree),
            UseTree::Rename(rename) => {
                self.aliases
                    .insert(rename.rename.to_string(), rename.ident.to_string());
            }
            _ => {}
        }
    }
}

struct Scanner<'a> {
    inventory: &'a mut Inventory,
    file: String,
    test: bool,
    scope: Scope,
}

impl Scanner<'_> {
    fn items(&mut self, items: &[Item]) {
        for item in items {
            if let Item::Use(import) = item {
                self.scope.import(&import.tree);
            }
        }
        for item in items {
            self.visit_item(item);
        }
    }

    fn name(&self, id: &syn::Ident) -> Option<String> {
        let id = id.to_string();
        let name = self.scope.aliases.get(&id).unwrap_or(&id);
        self.inventory.contains_key(name).then(|| name.clone())
    }

    fn record(
        &mut self,
        name: &str,
        kind: fn(&mut Evidence) -> &mut BTreeSet<String>,
        label: &str,
    ) {
        if let Some(entry) = self.inventory.get_mut(name) {
            let sites = if self.test {
                &mut entry.test_references
            } else {
                kind(entry)
            };
            sites.insert(format!("{}::{} ({label})", self.file, self.scope.function));
        }
    }

    fn constructor(&self, expr: &Expr) -> Option<String> {
        match expr {
            Expr::Struct(record) => self.name(&record.path.segments.last()?.ident),
            Expr::Call(call) => {
                let Expr::Path(path) = &*call.func else {
                    return None;
                };
                let mut segments = path.path.segments.iter().rev();
                if segments.next()?.ident != "new" {
                    return None;
                }
                self.name(&segments.next()?.ident)
            }
            _ => None,
        }
    }

    fn value(&self, expr: &Expr) -> Option<(String, bool)> {
        match expr {
            Expr::Path(path) => self
                .scope
                .locals
                .get(&path.path.get_ident()?.to_string())
                .cloned(),
            Expr::Reference(r) => self.value(&r.expr),
            Expr::Closure(c) => self.value(&c.body),
            Expr::Await(a) => self.value(&a.base),
            Expr::Block(block) => match block.block.stmts.last()? {
                Stmt::Expr(tail, None) => self.value(tail),
                _ => None,
            },
            Expr::MethodCall(call) if is_dispatch(call) => {
                self.value(call.args.last()?).map(|(name, _)| (name, true))
            }
            _ => self.constructor(expr).map(|name| (name, false)),
        }
    }

    fn bind(&mut self, id: &syn::Ident, value: Option<(String, bool)>) {
        if let Some(value) = value {
            self.scope.locals.insert(id.to_string(), value);
        } else {
            self.scope.locals.remove(&id.to_string());
        }
    }

    fn body(&mut self, id: &syn::Ident, attrs: &[syn::Attribute], block: &syn::Block) {
        let test = self.test;
        self.test |= test_only(attrs);
        self.scope.function = id.to_string();
        self.visit_block(block);
        self.test = test;
    }

    fn tokens(&mut self, tokens: proc_macro2::TokenStream) {
        for token in tokens {
            match token {
                proc_macro2::TokenTree::Group(g) => self.tokens(g.stream()),
                proc_macro2::TokenTree::Ident(id) => {
                    if let Some(name) = self.name(&id) {
                        self.record(&name, |e| &mut e.macro_references, "macro");
                    }
                }
                _ => {}
            }
        }
    }
}

// World helpers defer event construction until the listener check succeeds.
fn is_dispatch(call: &syn::ExprMethodCall) -> bool {
    matches!(
        call.method.to_string().as_str(),
        "fire" | "fire_blocking" | "plugin_event" | "cancelled_by_plugin" | "fire_block_event"
    )
}

impl<'ast> Visit<'ast> for Scanner<'_> {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let test = self.test;
        let scope = self.scope.clone();
        self.test |= test_only(&item.attrs);
        if let syn::Type::Path(path) = &*item.self_ty
            && let Some(segment) = path.path.segments.last()
            && let Some(name) = self.name(&segment.ident)
        {
            self.scope.aliases.insert("Self".into(), name);
        }
        visit::visit_item_impl(self, item);
        self.test = test;
        self.scope = scope;
    }

    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        if let Some((_, items)) = &module.content {
            let test = self.test;
            let scope = self.scope.clone();
            self.test |= test_only(&module.attrs);
            self.items(items);
            self.scope = scope;
            self.test = test;
        }
    }
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.body(&item.sig.ident, &item.attrs, &item.block);
    }
    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.body(&item.sig.ident, &item.attrs, &item.block);
    }
    fn visit_expr_closure(&mut self, closure: &'ast syn::ExprClosure) {
        struct Parameters<'a>(&'a mut Scope);

        impl Visit<'_> for Parameters<'_> {
            fn visit_pat_ident(&mut self, binding: &syn::PatIdent) {
                self.0.locals.remove(&binding.ident.to_string());
                visit::visit_pat_ident(self, binding);
            }
        }

        let scope = self.scope.clone();
        for input in &closure.inputs {
            Parameters(&mut self.scope).visit_pat(input);
        }
        self.visit_expr(&closure.body);
        self.scope = scope;
    }
    fn visit_block(&mut self, block: &'ast syn::Block) {
        let scope = self.scope.clone();
        visit::visit_block(self, block);
        self.scope = scope;
    }
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.scope.import(&item.tree);
    }
    fn visit_local(&mut self, local: &'ast syn::Local) {
        visit::visit_local(self, local);
        if let syn::Pat::Ident(binding) = &local.pat {
            self.bind(
                &binding.ident,
                local.init.as_ref().and_then(|init| self.value(&init.expr)),
            );
        }
    }
    fn visit_expr(&mut self, expr: &'ast Expr) {
        if let Some(name) = self.constructor(expr) {
            self.record(&name, |e| &mut e.construction, "constructed");
        }
        match expr {
            Expr::Assign(assign) => {
                if let Expr::Path(left) = &*assign.left
                    && let Some(id) = left.path.get_ident()
                {
                    self.bind(id, self.value(&assign.right));
                }
            }
            Expr::MethodCall(call) if is_dispatch(call) => {
                if let Some((name, _)) = call.args.last().and_then(|arg| self.value(arg)) {
                    if !self.test && self.scope.aliases.get("Self") == Some(&name) {
                        if let Some(entry) = self.inventory.get_mut(&name) {
                            entry.helpers.insert(self.scope.function.clone());
                        }
                    } else {
                        self.record(&name, |e| &mut e.dispatch, &call.method.to_string());
                    }
                }
            }
            Expr::Call(call) => {
                if let Expr::Path(path) = &*call.func
                    && let Some(method) = path.path.segments.last()
                    && method.ident != "new"
                    && let Some(owner) = path.path.segments.iter().rev().nth(1)
                    && let Some(name) = self.name(&owner.ident)
                    && !self.test
                    && let Some(entry) = self.inventory.get_mut(&name)
                {
                    entry
                        .calls
                        .entry(method.ident.to_string())
                        .or_default()
                        .insert(format!(
                            "{}::{} ({})",
                            self.file, self.scope.function, method.ident
                        ));
                }
            }
            Expr::Field(field) => {
                if let syn::Member::Named(id) = &field.member
                    && let Some((name, true)) = self.value(&field.base)
                {
                    self.record(&name, |e| &mut e.returned_fields_used, &id.to_string());
                }
            }
            _ => {}
        }
        visit::visit_expr(self, expr);
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.tokens(mac.tokens.clone());
        // Both Pumpkin macros take a server and event followed by labeled blocks.
        if let Some(method) = mac.path.segments.last()
            && matches!(
                method.ident.to_string().as_str(),
                "send_cancellable" | "send_cancellable_blocking"
            )
            && let Ok(block) = mac.parse_body::<syn::Block>()
            && let Some(Stmt::Expr(payload, _)) = block.stmts.get(1)
            && let Some((name, _)) = self.value(payload)
        {
            self.record(&name, |e| &mut e.dispatch, &method.ident.to_string());
            let scope = self.scope.clone();
            self.scope.locals.insert("event".into(), (name, true));
            self.visit_block(&block);
            self.scope = scope;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separates_callers_from_references() -> Result<(), syn::Error> {
        let source = syn::parse_file(
            r#"
            use events::{Join as Login, Leave};
            fn play() {
                let event = Login { user };
                let event = plugins.fire(server, event).await;
                consume(event.message);
                let event = Leave::new();
                opaque!(Leave::new());
                events.for_each(|(_, event)| plugins.fire(server, event));
                events.for_each(|_| plugins.fire(server, Login::new()));
                world.plugin_event(|| Damage::new());
                send_cancellable_blocking! {{server; Move::new(); 'after: {} }}
            }
            #[tokio::test]
            async fn fake_async() { plugins.fire(server, Leave::new()).await; }
            #[cfg(all(test, target_os = "linux"))]
            mod tests { fn fake() { plugins.fire(server, Leave::new()); } }
        "#,
        )?;
        let mut inventory: Inventory = ["Join", "Leave", "Damage", "Move"]
            .into_iter()
            .map(|name| (name.to_owned(), Evidence::default()))
            .collect();
        Scanner {
            inventory: &mut inventory,
            file: "example.rs".to_owned(),
            test: false,
            scope: Scope::default(),
        }
        .items(&source.items);
        for name in ["Join", "Damage", "Move"] {
            assert!(!inventory[name].dispatch.is_empty());
        }
        assert!(!inventory["Join"].returned_fields_used.is_empty());
        let leave = &inventory["Leave"];
        assert!(leave.dispatch.is_empty());
        assert!(!leave.test_references.is_empty());
        assert!(!leave.macro_references.is_empty());
        Ok(())
    }

    #[test]
    fn dispatch_inventory() -> Result<(), String> {
        report(true).map(drop)
    }
}
