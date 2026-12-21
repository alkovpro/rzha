mod bootstrap_aliases;
use rustpython_ast::Visitor;
use rustpython_parser::{ast, Parse};
use serde::Serialize;
mod closure_scope;
mod compiler;
mod delimiter_pattern;
mod enum_conversion;
mod linker;
mod private_names;
mod resolver;
use resolver::{absolute_from, Kind, Resolution, Resolver};
use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
struct Imports {
    requests: Vec<ImportRequest>,
    dynamic: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
struct ImportRequest {
    module: Option<String>,
    level: u32,
    names: Vec<String>,
}
impl Visitor for Imports {
    fn visit_stmt_import(&mut self, node: ast::StmtImport) {
        for alias in node.names {
            self.requests.push(ImportRequest {
                module: Some(alias.name.to_string()),
                level: 0,
                names: vec![],
            });
        }
    }
    fn visit_stmt_import_from(&mut self, node: ast::StmtImportFrom) {
        self.requests.push(ImportRequest {
            module: node.module.map(|m| m.to_string()),
            level: node.level.map(|l| l.to_u32()).unwrap_or(0),
            names: node.names.into_iter().map(|n| n.name.to_string()).collect(),
        });
    }
    fn visit_expr_call(&mut self, node: ast::ExprCall) {
        let dynamic = match node.func.as_ref() {
            ast::Expr::Name(name) => matches!(name.id.as_str(), "__import__" | "import_module"),
            ast::Expr::Attribute(attr) => attr.attr.as_str() == "import_module",
            _ => false,
        };
        if dynamic {
            self.dynamic.push(format!(
                "dynamic import call at byte {}",
                u32::from(node.range.start())
            ));
        }
        self.generic_visit_expr_call(node);
    }
}

#[derive(Serialize)]
struct ModuleReport {
    path: String,
    package: String,
    imports: Vec<ImportRequest>,
    resolutions: Vec<Resolution>,
    attribute_or_missing: BTreeSet<String>,
    dynamic_imports: Vec<String>,
    #[serde(rename = "standalone_blockers")]
    blockers: Vec<String>,
}
#[derive(Default, Serialize)]
struct Report {
    roots: Vec<PathBuf>,
    modules: Vec<ModuleReport>,
    unresolved: BTreeSet<String>,
    native: BTreeSet<String>,
    builtin: BTreeSet<String>,
    frozen: BTreeSet<String>,
    compilation_errors: Vec<String>,
    compilation_succeeded: bool,
}

fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let entry = PathBuf::from(
        args.next()
            .ok_or("usage: rzha ENTRY OUTPUT_DIR [IMPORT_ROOT ...] [--python EXECUTABLE]")?,
    );
    let out = PathBuf::from(args.next().ok_or("missing output directory")?);
    let mut roots = Vec::new();
    let mut python = None;
    let mut http_handler = None;
    while let Some(arg) = args.next() {
        if arg == "--python" {
            python = Some(args.next().ok_or("--python requires an executable")?);
        } else if arg == "--http-handler" {
            http_handler = Some(
                args.next()
                    .ok_or("--http-handler requires a module global")?,
            );
        } else if arg.starts_with("--") {
            return Err(format!("unknown option: {arg}").into());
        } else {
            roots.push(fs::canonicalize(arg)?);
        }
    }
    // A source entrypoint runs as a script: its directory is on the import path,
    // not an automatically inferred enclosing package root. Explicit roots take
    // precedence and can supply an application/package root when required.
    let script_root = fs::canonicalize(entry.parent().unwrap_or(Path::new(".")))?;
    if !roots.contains(&script_root) {
        roots.push(script_root);
    }
    let mut resolver = Resolver::new(roots);
    if let Some(python) = python {
        resolver.discover(&python)?;
    }
    fs::create_dir_all(&out)?;
    // Never leave an old native artifact looking like a successful new translation.
    let generated = out.join("main.rs");
    if generated.exists() {
        fs::remove_file(&generated)?;
    }
    let mut queue = vec![entry.clone()];
    let mut parent = entry.parent();
    while let Some(directory) = parent {
        let init = directory.join("__init__.py");
        if !init.is_file() {
            break;
        }
        queue.push(init);
        parent = directory.parent();
    }
    let mut seen = BTreeSet::new();
    let mut report = Report {
        roots: resolver.roots.clone(),
        ..Report::default()
    };
    let ir_path = out.join("ir.json");
    if ir_path.exists() {
        fs::remove_file(&ir_path)?;
    }
    while let Some(path) = queue.pop() {
        let path = fs::canonicalize(path)?;
        if !seen.insert(path.clone()) {
            continue;
        }
        let source = fs::read_to_string(&path)?;
        let package = resolver
            .roots
            .iter()
            .find_map(|root| {
                let relative = path.strip_prefix(root).ok()?;
                let parent = relative.parent()?;
                Some(
                    parent
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("."),
                )
            })
            .unwrap_or_default();
        let suite = match ast::Suite::parse(&source, &path.to_string_lossy()) {
            Ok(suite) => suite,
            Err(error) => {
                report.modules.push(ModuleReport {
                    path: path.display().to_string(),
                    package,
                    imports: vec![],
                    resolutions: vec![],
                    attribute_or_missing: BTreeSet::new(),
                    dynamic_imports: vec![],
                    blockers: vec![format!("parse error: {error}")],
                });
                continue;
            }
        };
        let mut imports = Imports::default();
        let mut blockers = Vec::new();
        for stmt in &suite {
            imports.visit_stmt(stmt.clone());
        }
        match compiler::lower(&suite) {
            Ok(_) => (),
            Err(errors) => blockers.extend(errors),
        }
        let mut resolutions = Vec::new();
        let mut attribute_or_missing = BTreeSet::new();
        for request in &imports.requests {
            let name = match absolute_from(&package, request.level, request.module.as_deref()) {
                Ok(name) => name,
                Err(error) => {
                    blockers.push(error);
                    continue;
                }
            };
            let base = resolver.resolve(&name);
            let can_have_children = matches!(base.kind, Kind::Source | Kind::Namespace);
            enqueue(&base, &mut queue, &mut report);
            resolutions.push(base);
            if can_have_children {
                for alias in &request.names {
                    if alias == "*" {
                        continue;
                    }
                    let child = resolver.resolve(&format!("{name}.{alias}"));
                    if child.kind == Kind::Missing {
                        // Could be an exported attribute, so absence of a child
                        // module is not by itself an unresolved import.
                        attribute_or_missing.insert(child.name);
                    } else {
                        enqueue(&child, &mut queue, &mut report);
                        resolutions.push(child);
                    }
                }
            }
        }
        report.modules.push(ModuleReport {
            path: path.display().to_string(),
            package,
            imports: imports.requests,
            resolutions,
            attribute_or_missing,
            dynamic_imports: imports.dynamic,
            blockers,
        });
    }
    let compiled = match linker::compile(&entry, &resolver) {
        Ok(module)
            if http_handler.as_ref().is_some_and(|handler| {
                module
                    .exports
                    .get("__main__")
                    .and_then(|fields| fields.get(handler))
                    != Some(&linker::symbol("__main__", handler))
            }) =>
        {
            report
                .compilation_errors
                .push("--http-handler requires an assigned entry-module global".into());
            None
        }
        Ok(module) => Some(module),
        Err(errors) => {
            report.compilation_errors = errors;
            None
        }
    };
    let success = compiled.is_some();
    report.compilation_succeeded = success;
    fs::write(
        out.join("report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    if success {
        let module = compiled.ok_or("entry module was not lowered")?;
        fs::write(&ir_path, serde_json::to_string_pretty(&module)?)?;
        fs::write(generated, module.emit(http_handler.as_deref()))?;
    }
    println!(
        "Parsed {} modules; {} unresolved imports; translation {}. Report: {}",
        report.modules.len(),
        report.unresolved.len(),
        if success { "succeeded" } else { "blocked" },
        out.join("report.json").display()
    );
    Ok(success)
}

fn enqueue(resolution: &Resolution, queue: &mut Vec<PathBuf>, report: &mut Report) {
    queue.extend(resolution.packages.iter().cloned());
    match resolution.kind {
        Kind::Source => queue.extend(resolution.path.iter().cloned()),
        Kind::Missing => {
            report.unresolved.insert(resolution.name.clone());
        }
        Kind::NativeExtension => {
            report.native.insert(resolution.name.clone());
        }
        Kind::Builtin => {
            report.builtin.insert(resolution.name.clone());
        }
        Kind::Frozen => {
            report.frozen.insert(resolution.name.clone());
        }
        Kind::Namespace => (),
    }
}
fn main() {
    match run() {
        Ok(true) => (),
        Ok(false) => std::process::exit(2),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovers_nested_imports() {
        let suite = ast::Suite::parse("def f():\n    import django.http\n", "test").unwrap();
        let mut imports = Imports::default();
        for stmt in suite {
            imports.visit_stmt(stmt);
        }
        assert!(imports
            .requests
            .iter()
            .any(|r| r.module.as_deref() == Some("django.http")));
    }
}
