// CPython exposes each bootstrap module under a frozen name and a package name.
use rustpython_ast::{text_size::TextRange, Fold, Stmt, StmtImport, StmtImportFrom};
use std::{collections::BTreeMap, convert::Infallible};

use crate::resolver::{Kind, Resolver};

pub type Aliases = BTreeMap<&'static str, &'static str>;

pub fn target_aliases(resolver: &Resolver) -> Aliases {
    [
        ("_frozen_importlib", "importlib._bootstrap"),
        (
            "_frozen_importlib_external",
            "importlib._bootstrap_external",
        ),
    ]
    .into_iter()
    .filter(|(alias, canonical)| {
        resolver.resolve(alias).kind == Kind::Frozen
            && resolver.stdlib.as_ref().is_some_and(|root| {
                resolver.resolve(canonical).path
                    == Some(root.join(canonical.replace('.', "/")).with_extension("py"))
            })
    })
    .collect()
}

pub fn normalize(body: Vec<Stmt>, aliases: &Aliases) -> Vec<Stmt> {
    struct Imports<'a>(&'a Aliases);
    impl Fold<TextRange> for Imports<'_> {
        type TargetU = TextRange;
        type Error = Infallible;
        type UserContext = ();
        fn will_map_user(&mut self, _: &TextRange) {}
        fn map_user(&mut self, r: TextRange, _: ()) -> Result<TextRange, Infallible> {
            Ok(r)
        }
        fn fold_stmt_import(&mut self, mut stmt: StmtImport) -> Result<StmtImport, Infallible> {
            for entry in &mut stmt.names {
                if let Some(&canonical) = self.0.get(entry.name.as_str()) {
                    entry.asname.get_or_insert_with(|| entry.name.clone());
                    entry.name = canonical.into();
                }
            }
            Ok(stmt)
        }
        fn fold_stmt_import_from(
            &mut self,
            mut stmt: StmtImportFrom,
        ) -> Result<StmtImportFrom, Infallible> {
            if stmt.level.is_none_or(|level| level.to_u32() == 0) {
                if let Some(name) = &mut stmt.module {
                    if let Some(&canonical) = self.0.get(name.as_str()) {
                        *name = canonical.into();
                    }
                }
            }
            Ok(stmt)
        }
    }
    let mut imports = Imports(aliases);
    body.into_iter()
        .map(|s| imports.fold_stmt(s).unwrap())
        .collect()
}
