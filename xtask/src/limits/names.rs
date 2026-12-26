//! What expressions and names in a test stand for: a number written out, a range, or something measured.

use std::collections::HashMap;

use syn::visit::{self, Visit};
use syn::{Expr, Lit, Local, Pat, PatIdent};

/// What a name in a test file stands for.
#[derive(Clone, Copy, PartialEq)]
pub enum Meaning {
    /// A number written out, whole or with a decimal point.
    Whole,
    Decimal,
    Range,
    /// Anything else, or two different things.
    Other,
}

#[derive(Clone, Default)]
pub struct Names {
    /// Of the constants in every file of the test crate.
    shared: HashMap<String, Meaning>,
    /// Of the file at hand.
    own: HashMap<String, Meaning>,
}

impl Names {
    pub fn of_crate<'f>(all: impl IntoIterator<Item = &'f syn::File>) -> Names {
        let mut shared = Names::default();
        for file in all {
            shared.items(&file.items);
        }
        Names { shared: shared.own, own: HashMap::new() }
    }

    fn items(&mut self, items: &[syn::Item]) {
        for item in items {
            match item {
                syn::Item::Mod(inner) => self.items(inner.content.as_ref().map(|(_, items)| &items[..]).unwrap_or_default()),
                syn::Item::Const(_) | syn::Item::Static(_) | syn::Item::Impl(_) => self.visit_item(item),
                syn::Item::Fn(f) => self.function(f),
                _ => {}
            }
        }
    }

    /// A function that only gives a number is a name for it.
    fn function(&mut self, f: &syn::ItemFn) {
        let gives = |block: &syn::Block| matches!(&block.stmts[..], [syn::Stmt::Expr(e, None)] if self.constant(e));
        if f.sig.inputs.is_empty() && gives(&f.block) {
            let value = f.block.stmts.iter().find_map(|s| if let syn::Stmt::Expr(e, None) = s { Some(e) } else { None });
            self.add(&f.sig.ident, value);
        }
    }

    pub fn and_of(&self, file: &syn::File) -> Names {
        let mut names = self.clone();
        names.visit_file(file);
        names
    }

    fn add(&mut self, name: &syn::Ident, value: Option<&Expr>) {
        let meaning = value.map_or(Meaning::Other, |v| self.meaning(v));
        self.own.entry(name.to_string()).and_modify(|m| *m = if *m == meaning { meaning } else { Meaning::Other }).or_insert(meaning);
    }

    /// What an expression is, here or where its name comes from.
    pub fn meaning(&self, e: &Expr) -> Meaning {
        match bare(e) {
            Expr::Range(_) => Meaning::Range,
            Expr::Call(call) if call.args.is_empty() => self.meaning(&call.func),
            Expr::Path(p) => {
                let parts: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
                let name = parts.last().cloned().unwrap_or_default();
                // Such as `f64::INFINITY`. A value that is not a number passes nothing, so it hides nothing.
                if name != "NAN" && matches!(&parts[..], [.., of, _] if of == "f64" || of == "f32" || of == "consts") {
                    return Meaning::Decimal;
                }
                let own = self.own.get(&name).filter(|_| p.path.segments.len() == 1);
                own.or_else(|| self.shared.get(&name)).copied().unwrap_or(Meaning::Other)
            }
            e if !constant(e) => Meaning::Other,
            e if decimal(e) => Meaning::Decimal,
            _ => Meaning::Whole,
        }
    }

    /// Whether the file at hand gives something this name.
    pub fn is_given(&self, name: &str) -> bool {
        self.own.contains_key(name)
    }

    pub fn constant(&self, e: &Expr) -> bool {
        matches!(self.meaning(e), Meaning::Whole | Meaning::Decimal)
    }

    pub fn any_decimal<'e>(&self, all: impl IntoIterator<Item = &'e Expr>) -> bool {
        all.into_iter().any(|e| self.meaning(e) == Meaning::Decimal)
    }
}

impl<'ast> Visit<'ast> for Names {
    fn visit_local(&mut self, l: &'ast Local) {
        let pattern = if let Pat::Type(typed) = &l.pat { &*typed.pat } else { &l.pat };
        let value = l.init.as_ref().map(|i| &*i.expr);
        match pattern {
            Pat::Ident(p) if p.mutability.is_none() => {
                self.add(&p.ident, value);
                value.iter().for_each(|v| self.visit_expr(v));
            }
            _ => visit::visit_local(self, l),
        }
    }

    fn visit_pat_ident(&mut self, p: &'ast PatIdent) {
        self.add(&p.ident, None);
    }

    fn visit_item_const(&mut self, c: &'ast syn::ItemConst) {
        self.add(&c.ident, Some(&c.expr));
    }

    fn visit_item_static(&mut self, s: &'ast syn::ItemStatic) {
        self.add(&s.ident, Some(&s.expr));
    }

    fn visit_impl_item_const(&mut self, c: &'ast syn::ImplItemConst) {
        self.add(&c.ident, Some(&c.expr));
    }

    fn visit_use_rename(&mut self, u: &'ast syn::UseRename) {
        if let Some(meaning) = self.shared.get(&u.ident.to_string()) {
            self.own.insert(u.rename.to_string(), *meaning);
        }
    }
}

/// What a closure without a value gives, or what stands in `Some(...)`.
pub fn inside(e: &Expr) -> &Expr {
    match bare(e) {
        Expr::Closure(c) => inside(&c.body),
        Expr::Call(call) if matches!(bare(&call.func), Expr::Path(p) if p.path.is_ident("Some") || p.path.is_ident("Ok")) => {
            call.args.first().map_or(e, inside)
        }
        _ => e,
    }
}

/// An expression without the brackets around it.
pub fn bare(e: &Expr) -> &Expr {
    match e {
        Expr::Paren(inner) => bare(&inner.expr),
        Expr::Group(inner) => bare(&inner.expr),
        Expr::Reference(inner) => bare(&inner.expr),
        _ => e,
    }
}

pub fn literal(e: &Expr) -> Option<&Lit> {
    match bare(e) {
        Expr::Lit(e) => Some(&e.lit),
        Expr::Unary(e) => literal(&e.expr),
        Expr::Cast(e) => literal(&e.expr),
        _ => None,
    }
}

/// Whether an expression is made of written-out numbers alone.
fn constant(e: &Expr) -> bool {
    match bare(e) {
        Expr::Binary(e) => constant(&e.left) && constant(&e.right),
        Expr::Unary(e) => constant(&e.expr),
        Expr::Cast(e) => constant(&e.expr),
        Expr::Lit(e) => matches!(e.lit, Lit::Float(_) | Lit::Int(_) | Lit::Bool(_)),
        Expr::Block(e) => matches!(&e.block.stmts[..], [syn::Stmt::Expr(inner, None)] if constant(inner)),
        // `f64::from(3)` or `3_f64.sqrt()`. Any other call may measure.
        Expr::Call(e) => matches!(bare(&e.func), Expr::Path(p) if converts(&p.path)) && e.args.iter().all(constant),
        Expr::MethodCall(e) => constant(&e.receiver) && e.args.iter().all(constant),
        _ => false,
    }
}

/// Whether a path is that of `f64::from` or the like.
fn converts(path: &syn::Path) -> bool {
    let parts: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    matches!(&parts[..], [of, from] if from == "from" && of.starts_with(['f', 'i', 'u']) && of[1..].parse::<u8>().is_ok())
}

/// Whether a constant expression has a number with a decimal point in it, or one of that type.
fn decimal(e: &Expr) -> bool {
    match bare(e) {
        Expr::Binary(e) => decimal(&e.left) || decimal(&e.right),
        Expr::Unary(e) => decimal(&e.expr),
        Expr::Cast(e) => matches!(&*e.ty, syn::Type::Path(t) if t.path.is_ident("f64") || t.path.is_ident("f32")) || decimal(&e.expr),
        Expr::Lit(e) => matches!(&e.lit, Lit::Float(_)) || matches!(&e.lit, Lit::Int(n) if n.suffix().starts_with('f')),
        _ => false,
    }
}
