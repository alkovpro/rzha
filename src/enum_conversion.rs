// Match the name predicates used by stdlib enum._convert_ over native constants.
use rustpython_parser::ast;

pub struct Conversion<'a> {
    pub base: &'a str,
    pub name: &'a str,
    pub prefix: &'a str,
    pub source: Option<&'a str>,
    pub uppercase: bool,
    pub excluded: Option<&'a str>,
}

pub fn conversion(stmt: &ast::Stmt) -> Option<Conversion<'_>> {
    let ast::Stmt::Expr(stmt) = stmt else {
        return None;
    };
    let ast::Expr::Call(call) = stmt.value.as_ref() else {
        return None;
    };
    let ast::Expr::Attribute(method) = call.func.as_ref() else {
        return None;
    };
    let ast::Expr::Name(base) = method.value.as_ref() else {
        return None;
    };
    if method.attr.as_str() != "_convert_" {
        return None;
    }
    let source = match call.keywords.as_slice() {
        [] => None,
        [k] if k.arg.as_ref()?.as_str() == "source" => {
            let ast::Expr::Name(n) = &k.value else {
                return None;
            };
            Some(n.id.as_str())
        }
        _ => return None,
    };
    let [ast::Expr::Constant(class), ast::Expr::Name(module), ast::Expr::Lambda(filter)] =
        call.args.as_slice()
    else {
        return None;
    };
    let ast::Constant::Str(name) = &class.value else {
        return None;
    };
    if module.id.as_str() != "__name__"
        || !name
            .bytes()
            .next()
            .is_some_and(|c| c == b'_' || c.is_ascii_alphabetic())
        || !name.bytes().all(|c| c == b'_' || c.is_ascii_alphanumeric())
    {
        return None;
    }
    let args = &filter.args;
    let [param] = args.args.as_slice() else {
        return None;
    };
    if param.default.is_some()
        || !args.posonlyargs.is_empty()
        || !args.kwonlyargs.is_empty()
        || args.kwarg.is_some()
        || args.vararg.is_some()
    {
        return None;
    }
    let is_param = |expr: &ast::Expr| matches!(expr,ast::Expr::Name(n) if n.id==param.def.arg);
    let receiver = |c: &ast::ExprCall, attr: &str| {
        c.keywords.is_empty()
            && matches!(c.func.as_ref(),ast::Expr::Attribute(a) if a.attr.as_str()==attr && is_param(&a.value))
    };
    let mut uppercase = false;
    let mut excluded = None;
    let starts = match filter.body.as_ref() {
        ast::Expr::Call(c) => c,
        ast::Expr::BoolOp(pred) if pred.op == ast::BoolOp::And => match pred.values.as_slice() {
            [ast::Expr::Call(upper), ast::Expr::Call(starts)]
                if receiver(upper, "isupper") && upper.args.is_empty() =>
            {
                uppercase = true;
                starts
            }
            [ast::Expr::Call(starts), ast::Expr::Compare(test)]
                if is_param(&test.left) && test.ops.as_slice() == [ast::CmpOp::NotEq] =>
            {
                let [ast::Expr::Constant(k)] = test.comparators.as_slice() else {
                    return None;
                };
                let ast::Constant::Str(value) = &k.value else {
                    return None;
                };
                excluded = Some(value.as_str());
                starts
            }
            _ => return None,
        },
        _ => return None,
    };
    if !receiver(starts, "startswith") {
        return None;
    }
    let [ast::Expr::Constant(k)] = starts.args.as_slice() else {
        return None;
    };
    let ast::Constant::Str(prefix) = &k.value else {
        return None;
    };
    Some(Conversion {
        base: base.id.as_str(),
        name,
        prefix,
        source,
        uppercase,
        excluded,
    })
}
