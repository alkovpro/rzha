//! Apply lexical class name mangling before module names are linked.
use rustpython_ast::{
    fold, text_size::TextRange, Arg, ExprAttribute, ExprName, Fold, Identifier, Stmt,
};
use std::convert::Infallible;

pub fn key(class: &str, name: &str) -> String {
    let owner = class.rsplit('.').next().unwrap().trim_start_matches('_');
    if name.starts_with("__") && !name.ends_with("__") && !name.contains('.') && !owner.is_empty() {
        format!("_{owner}{name}")
    } else {
        name.to_owned()
    }
}

pub fn class_body(class: &str, body: Vec<Stmt>) -> Vec<Stmt> {
    struct Names<'a>(&'a str);
    impl Names<'_> {
        fn rename(&self, name: &mut Identifier) {
            if name.starts_with("__") {
                *name = key(self.0, name.as_str()).into();
            }
        }
    }
    impl Fold<TextRange> for Names<'_> {
        type TargetU = TextRange;
        type Error = Infallible;
        type UserContext = ();
        fn will_map_user(&mut self, _: &TextRange) {}
        fn map_user(&mut self, range: TextRange, _: ()) -> Result<TextRange, Infallible> {
            Ok(range)
        }
        fn fold_expr_name(&mut self, mut n: ExprName) -> Result<ExprName, Infallible> {
            self.rename(&mut n.id);
            Ok(n)
        }
        fn fold_expr_attribute(
            &mut self,
            mut n: ExprAttribute,
        ) -> Result<ExprAttribute, Infallible> {
            self.rename(&mut n.attr);
            fold::fold_expr_attribute(self, n)
        }
        fn fold_arg(&mut self, mut n: Arg) -> Result<Arg, Infallible> {
            self.rename(&mut n.arg);
            fold::fold_arg(self, n)
        }
        fn fold_stmt_class_def(
            &mut self,
            n: rustpython_ast::StmtClassDef,
        ) -> Result<rustpython_ast::StmtClassDef, Infallible> {
            // Nested class definitions have their own lexical scope. They are
            // currently rejected in lowering.
            Ok(n)
        }
    }
    let mut names = Names(class);
    body.into_iter()
        .map(|s| names.fold_stmt(s).unwrap())
        .collect()
}
