//! Lexical names for native nested function declarations.
use rustpython_ast::{self as ast, Visitor};
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Names {
    pub bound: BTreeSet<String>,
    pub reads: BTreeSet<String>,
    pub nonlocal: BTreeSet<String>,
}

impl Names {
    pub fn function(f: &ast::StmtFunctionDef) -> Self {
        let mut names = Self::default();
        names.bound.extend(
            f.args
                .posonlyargs
                .iter()
                .chain(&f.args.args)
                .chain(&f.args.kwonlyargs)
                .map(|p| p.def.arg.to_string()),
        );
        names.bound.extend(
            [&f.args.vararg, &f.args.kwarg]
                .into_iter()
                .flatten()
                .map(|p| p.arg.to_string()),
        );
        for stmt in &f.body {
            names.visit_stmt(stmt.clone());
        }
        names.bound.retain(|n| !names.nonlocal.contains(n));
        names.reads.retain(|n| !names.bound.contains(n));
        names.reads.extend(names.nonlocal.iter().cloned());
        names
    }
    fn comprehension(&mut self, clauses: Vec<ast::Comprehension>, result: Vec<ast::Expr>) {
        let mut inner = Self::default();
        for clause in clauses {
            let mut iter = Self::default();
            iter.visit_expr(clause.iter);
            self.reads
                .extend(iter.reads.difference(&inner.bound).cloned());
            self.bound.extend(iter.bound);
            inner.visit_expr(clause.target);
            for filter in clause.ifs {
                inner.visit_expr(filter);
            }
        }
        for expr in result {
            inner.visit_expr(expr);
        }
        self.reads
            .extend(inner.reads.difference(&inner.bound).cloned());
    }
}
impl Visitor for Names {
    fn visit_expr_name(&mut self, n: ast::ExprName) {
        if n.ctx == ast::ExprContext::Load {
            self.reads.insert(n.id.to_string());
        } else {
            self.bound.insert(n.id.to_string());
        }
    }
    fn visit_stmt_nonlocal(&mut self, n: ast::StmtNonlocal) {
        self.nonlocal
            .extend(n.names.into_iter().map(|n| n.to_string()));
    }
    fn visit_stmt_function_def(&mut self, f: ast::StmtFunctionDef) {
        self.bound.insert(f.name.to_string());
        self.reads.extend(Self::function(&f).reads);
        for p in f
            .args
            .posonlyargs
            .into_iter()
            .chain(f.args.args)
            .chain(f.args.kwonlyargs)
        {
            if let Some(default) = p.default {
                self.visit_expr(*default);
            }
        }
        for d in f.decorator_list {
            self.visit_expr(d);
        }
    }
    fn visit_stmt_class_def(&mut self, c: ast::StmtClassDef) {
        self.bound.insert(c.name.to_string());
    }
    fn visit_expr_lambda(&mut self, _: ast::ExprLambda) {}
    fn visit_keyword(&mut self, k: ast::Keyword) {
        self.visit_expr(k.value);
    }
    fn visit_withitem(&mut self, w: ast::WithItem) {
        self.visit_expr(w.context_expr);
        if let Some(v) = w.optional_vars {
            self.visit_expr(*v);
        }
    }
    fn visit_excepthandler_except_handler(&mut self, h: ast::ExceptHandlerExceptHandler) {
        self.bound.extend(h.name.iter().map(|n| n.to_string()));
        self.generic_visit_excepthandler_except_handler(h);
    }
    fn visit_expr_list_comp(&mut self, c: ast::ExprListComp) {
        self.comprehension(c.generators, vec![*c.elt]);
    }
    fn visit_expr_generator_exp(&mut self, c: ast::ExprGeneratorExp) {
        self.comprehension(c.generators, vec![*c.elt]);
    }
    fn visit_expr_dict_comp(&mut self, c: ast::ExprDictComp) {
        self.comprehension(c.generators, vec![*c.key, *c.value]);
    }
    fn visit_expr_set_comp(&mut self, c: ast::ExprSetComp) {
        self.comprehension(c.generators, vec![*c.elt]);
    }
}
