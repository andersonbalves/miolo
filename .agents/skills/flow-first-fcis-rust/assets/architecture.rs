//! Layer-boundary gate: parses every file and checks the paths it names.

use std::fs;
use std::path::{Path, PathBuf};

use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Attribute, ItemUse, Meta, Token, UseTree};

const IO: &[&str] = &[
    "std::fs",
    "std::net",
    "std::process",
    "std::env",
    "std::io",
    "std::thread",
    "tokio",
    "axum",
    "tower",
    "hyper",
    "reqwest",
    "sqlx",
    "diesel",
    "sea_orm",
    "redis",
    "clap",
    "ratatui",
    "crossterm",
    "tracing",
    "log",
    "rand",
    "serde",
    "serde_json",
];
const TRANSPORT: &[&str] = &["axum", "tower", "hyper", "clap", "ratatui", "crossterm"];
const DRIVERS: &[&str] = &["sqlx", "reqwest"];

#[derive(Default)]
struct Paths(Vec<String>);

impl<'ast> Visit<'ast> for Paths {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        flatten("", &item.tree, &mut self.0);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if path.segments.len() > 1 {
            let names: Vec<_> = path.segments.iter().map(|s| s.ident.to_string()).collect();
            self.0.push(names.join("::"));
        }
        visit::visit_path(self, path);
    }

    /// `#[derive(sqlx::Type)]` hides its paths in unparsed tokens.
    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if let Meta::List(list) = &attribute.meta
            && let Ok(paths) =
                list.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
        {
            paths.iter().for_each(|path| self.visit_path(path));
        }
        visit::visit_attribute(self, attribute);
    }
}

fn flatten(prefix: &str, tree: &UseTree, found: &mut Vec<String>) {
    match tree {
        UseTree::Path(p) => flatten(&format!("{prefix}{}::", p.ident), &p.tree, found),
        UseTree::Group(g) => g.items.iter().for_each(|item| flatten(prefix, item, found)),
        UseTree::Name(n) => found.push(format!("{prefix}{}", n.ident)),
        UseTree::Rename(r) => found.push(format!("{prefix}{}", r.ident)),
        UseTree::Glob(_) => found.push(prefix.trim_end_matches("::").to_owned()),
    }
}

/// `name` occurs in `path` as whole segments.
fn mentions(path: &str, name: &str) -> bool {
    format!("::{path}::").contains(&format!("::{name}::"))
}

fn violations(source: &str, forbidden: &[&[&str]]) -> Vec<String> {
    let mut paths = Paths::default();
    paths.visit_file(&syn::parse_file(source).unwrap());
    let names: Vec<&str> = forbidden.concat();
    paths
        .0
        .retain(|path| names.iter().any(|name| mentions(path, name)));
    paths.0
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    entries
        .flat_map(|path| {
            if path.is_dir() {
                rust_files(&path)
            } else {
                vec![path]
            }
        })
        .filter(|path| path.extension().is_some_and(|e| e == "rs"))
        .collect()
}

fn assert_layer(layer: &str, forbidden: &[&[&str]]) {
    let files = rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join(layer),
    );
    assert!(
        !files.is_empty(),
        "src/{layer} has no files: the gate would pass vacuously"
    );
    for file in files {
        let found = violations(&fs::read_to_string(&file).unwrap(), forbidden);
        assert!(
            found.is_empty(),
            "{} crosses its boundary: {found:?}",
            file.display()
        );
    }
}

#[test]
fn domain_names_no_outer_layer_and_no_io() {
    assert_layer(
        "domain",
        &[&["application", "adapters", "tui", "bootstrap"], IO],
    );
}

#[test]
fn application_names_no_transport_driver_or_entry_layer() {
    assert_layer(
        "application",
        &[&["inbound", "tui", "bootstrap"], TRANSPORT, DRIVERS],
    );
}

#[test]
fn entry_layers_never_bypass_application() {
    assert_layer(
        "adapters/inbound",
        &[&["outbound", "tui", "bootstrap"], DRIVERS],
    );
    assert_layer("tui", &[&["adapters", "bootstrap"], DRIVERS]);
}

#[test]
fn outbound_names_no_flow_or_entry_layer() {
    assert_layer(
        "adapters/outbound",
        &[&["application", "inbound", "tui", "bootstrap"], TRANSPORT],
    );
}

#[test]
fn the_gate_catches_every_way_to_name_a_path() {
    for source in [
        "use std::fs;",
        "use std::{\n    collections::HashMap,\n    fs::File,\n};",
        "use crate::{adapters::outbound, domain};",
        "fn f() { super::super::adapters::g(); }",
        "fn f() { tracing::info!(\"x\"); }",
        "#[derive(Debug, sqlx::Type)] struct S;",
    ] {
        assert!(
            !violations(source, &[&["adapters"], IO]).is_empty(),
            "missed: {source}"
        );
    }
    assert!(violations("// std::fs\nfn f(log: u8) -> u8 { log }", &[IO]).is_empty());
}
