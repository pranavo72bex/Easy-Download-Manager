// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The names statements and patterns declare, and whether a function says `arguments`.

use crate::ast::*;

use super::*;

/// The names `var` declares in a statement (and in its blocks, not in nested functions).
pub(super) fn var_names(st: &Stmt, out: &mut Vec<Name>) {
    match st {
        Stmt::Var(VarKind::Var, decls) => {
            for (p, _) in decls {
                pattern_names(p, out);
            }
        }
        Stmt::Block(body) => {
            for s in body {
                var_names(s, out);
            }
        }
        Stmt::If(_, a, b) => {
            var_names(a, out);
            if let Some(b) = b {
                var_names(b, out);
            }
        }
        Stmt::For { init, body, .. } => {
            if let Some(init) = init {
                var_names(init, out);
            }
            var_names(body, out);
        }
        Stmt::ForIn { left, body, .. } => {
            if let ForTarget::Declare(VarKind::Var, p) = left {
                pattern_names(p, out);
            }
            var_names(body, out);
        }
        Stmt::While(_, body) | Stmt::DoWhile(body, _) | Stmt::Labeled(_, body) => {
            var_names(body, out)
        }
        Stmt::Try {
            block,
            handler,
            finalizer,
        } => {
            for s in block {
                var_names(s, out);
            }
            if let Some((_, h)) = handler {
                for s in h {
                    var_names(s, out);
                }
            }
            if let Some(f) = finalizer {
                for s in f {
                    var_names(s, out);
                }
            }
        }
        Stmt::Switch(_, cases) => {
            for (_, body) in cases {
                for s in body {
                    var_names(s, out);
                }
            }
        }
        // A function declared in a block is a `var` of the function around it too.
        Stmt::Function(f) => {
            if let Some(n) = &f.name {
                out.push(n.clone());
            }
        }
        _ => {}
    }
}

/// The names a pattern binds.
pub fn pattern_names(p: &Pattern, out: &mut Vec<Name>) {
    match p {
        Pattern::Name(n) => out.push(n.clone()),
        Pattern::Place(_) => {}
        Pattern::Array(items, rest) => {
            for i in items.iter().flatten() {
                pattern_names(i, out);
            }
            if let Some(r) = rest {
                pattern_names(r, out);
            }
        }
        Pattern::Object(props, rest) => {
            for (_, p) in props {
                pattern_names(p, out);
            }
            if let Some(r) = rest {
                pattern_names(r, out);
            }
        }
        Pattern::Default(p, _) => pattern_names(p, out),
    }
}

/// The name a plain pattern is (to name an anonymous function after it).
pub(super) fn pattern_name(p: &Pattern) -> Option<&Name> {
    match p {
        Pattern::Name(n) => Some(n),
        _ => None,
    }
}

/// The expression a pattern is, where it is a place (`a.b += 1`).
pub(super) fn pattern_expr(p: &Pattern) -> Option<&Expr> {
    match p {
        Pattern::Place(e) => Some(e),
        _ => None,
    }
}

/// An expression as an error names it (`a.b is not a function`).
pub(super) fn describe(e: &Expr) -> String {
    match e {
        Expr::Name(n) => n.to_string(),
        Expr::Member { object, key, .. } => {
            let o = describe(object);
            match &**key {
                MemberKey::Name(n) => format!("{o}.{n}"),
                MemberKey::Private(n) => format!("{o}.#{n}"),
                MemberKey::Computed(_) => format!("{o}[…]"),
            }
        }
        Expr::This => "this".into(),
        Expr::Call { callee, .. } => format!("{}(…)", describe(callee)),
        _ => "expression".into(),
    }
}

/// Whether the function's code names `arguments` (outside functions of its own, arrows aside).
pub(super) fn names_arguments(f: &Function) -> bool {
    fn in_stmt(s: &Stmt) -> bool {
        match s {
            Stmt::Var(_, decls) => decls
                .iter()
                .any(|(p, v)| in_pattern(p) || v.as_ref().is_some_and(in_expr)),
            Stmt::Function(_) | Stmt::Class(_) | Stmt::Empty | Stmt::Debugger => false,
            Stmt::Expr(e) | Stmt::Throw(e) => in_expr(e),
            Stmt::Block(b) => b.iter().any(in_stmt),
            Stmt::If(t, a, b) => in_expr(t) || in_stmt(a) || b.as_deref().is_some_and(in_stmt),
            Stmt::For {
                init,
                test,
                update,
                body,
            } => {
                init.as_deref().is_some_and(in_stmt)
                    || test.as_ref().is_some_and(in_expr)
                    || update.as_ref().is_some_and(in_expr)
                    || in_stmt(body)
            }
            Stmt::ForIn { right, body, .. } => in_expr(right) || in_stmt(body),
            Stmt::While(t, b) | Stmt::DoWhile(b, t) => in_expr(t) || in_stmt(b),
            Stmt::Return(v) => v.as_ref().is_some_and(in_expr),
            Stmt::Break(_) | Stmt::Continue(_) => false,
            Stmt::Try {
                block,
                handler,
                finalizer,
            } => {
                block.iter().any(in_stmt)
                    || handler.as_ref().is_some_and(|(_, h)| h.iter().any(in_stmt))
                    || finalizer.as_ref().is_some_and(|f| f.iter().any(in_stmt))
            }
            Stmt::Switch(v, cases) => {
                in_expr(v)
                    || cases
                        .iter()
                        .any(|(t, b)| t.as_ref().is_some_and(in_expr) || b.iter().any(in_stmt))
            }
            Stmt::Labeled(_, b) => in_stmt(b),
        }
    }
    fn in_pattern(p: &Pattern) -> bool {
        match p {
            Pattern::Name(_) => false,
            Pattern::Place(e) => in_expr(e),
            Pattern::Default(p, d) => in_pattern(p) || in_expr(d),
            Pattern::Array(items, rest) => {
                items.iter().flatten().any(in_pattern) || rest.as_deref().is_some_and(in_pattern)
            }
            Pattern::Object(props, rest) => {
                props.iter().any(|(_, p)| in_pattern(p)) || rest.as_deref().is_some_and(in_pattern)
            }
        }
    }
    fn in_args(args: &[Arg]) -> bool {
        args.iter().any(|a| in_expr(&a.value))
    }
    fn in_expr(e: &Expr) -> bool {
        match e {
            Expr::Name(n) => &**n == "arguments",
            // An arrow's `arguments` is the function's around it.
            Expr::Function(f) => {
                f.arrow && (f.body.iter().any(in_stmt) || f.params.iter().any(in_pattern))
            }
            Expr::Class(_) => false,
            Expr::Template(_, v) | Expr::Sequence(v) => v.iter().any(in_expr),
            Expr::Tagged(t, _, v) => in_expr(t) || v.iter().any(in_expr),
            Expr::Array(items) => items.iter().flatten().any(|a| in_expr(&a.value)),
            Expr::Object(props) => props.iter().any(|p| match p {
                Prop_::Value(k, v) => in_key(k) || in_expr(v),
                Prop_::Spread(v) => in_expr(v),
                Prop_::Getter(k, _) | Prop_::Setter(k, _) => in_key(k),
            }),
            Expr::Unary(_, v) | Expr::Await(v) | Expr::Chain(v) => in_expr(v),
            Expr::Update { target, .. } => in_expr(target),
            Expr::Binary(_, a, b) | Expr::Logical(_, a, b) => in_expr(a) || in_expr(b),
            Expr::Assign(_, p, v) => in_pattern(p) || in_expr(v),
            Expr::Conditional(a, b, c) => in_expr(a) || in_expr(b) || in_expr(c),
            Expr::Call { callee, args, .. } => in_expr(callee) || in_args(args),
            Expr::New(c, args) => in_expr(c) || in_args(args),
            Expr::Member { object, key, .. } => {
                in_expr(object) || matches!(&**key, MemberKey::Computed(k) if in_expr(k))
            }
            Expr::Yield(v, _) => v.as_deref().is_some_and(in_expr),
            Expr::ArrowParams(args) => in_args(args),
            _ => false,
        }
    }
    fn in_key(k: &PropKey) -> bool {
        matches!(k, PropKey::Computed(e) if in_expr(e))
    }
    f.body.iter().any(in_stmt) || f.params.iter().any(in_pattern)
}
