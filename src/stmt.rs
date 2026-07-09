//! Swift statements: bindings, control flow (`if`/`else`, `switch`), etc.

use crate::expr::Expr;
use crate::types::SwiftType;

fn ind(n: usize) -> String {
    "    ".repeat(n)
}

pub(crate) fn body_block(stmts: &[Stmt], indent: usize) -> String {
    stmts
        .iter()
        .map(|s| s.to_swift(indent))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    Let,
    Var,
}

impl BindingKind {
    fn keyword(self) -> &'static str {
        match self {
            BindingKind::Let => "let",
            BindingKind::Var => "var",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Stmt {
    /// `let name: Type = value` / `var name: Type = value`
    Binding {
        kind: BindingKind,
        name: String,
        ty: Option<SwiftType>,
        value: Option<Expr>,
    },
    /// A bare expression used as a statement (e.g. a function call).
    Expr(Expr),
    Return(Option<Expr>),
    /// `target op value`, e.g. `count += 1` or `x = y`.
    Assign {
        target: Expr,
        op: String,
        value: Expr,
    },
    If(IfStmt),
    Switch(SwitchStmt),
    Break(Option<String>),
    Continue(Option<String>),
    /// Escape hatch for anything not modeled explicitly.
    Raw(String),
}

impl Stmt {
    pub fn let_binding<S: Into<String>>(name: S, ty: Option<SwiftType>, value: Option<Expr>) -> Stmt {
        Stmt::Binding {
            kind: BindingKind::Let,
            name: name.into(),
            ty,
            value,
        }
    }

    pub fn var_binding<S: Into<String>>(name: S, ty: Option<SwiftType>, value: Option<Expr>) -> Stmt {
        Stmt::Binding {
            kind: BindingKind::Var,
            name: name.into(),
            ty,
            value,
        }
    }

    pub fn expr(e: Expr) -> Stmt {
        Stmt::Expr(e)
    }

    pub fn return_(e: Option<Expr>) -> Stmt {
        Stmt::Return(e)
    }

    pub fn assign(target: Expr, value: Expr) -> Stmt {
        Stmt::Assign {
            target,
            op: "=".to_string(),
            value,
        }
    }

    pub fn compound_assign<S: Into<String>>(target: Expr, op: S, value: Expr) -> Stmt {
        Stmt::Assign {
            target,
            op: op.into(),
            value,
        }
    }

    pub fn raw<S: Into<String>>(s: S) -> Stmt {
        Stmt::Raw(s.into())
    }

    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        match self {
            Stmt::Binding {
                kind,
                name,
                ty,
                value,
            } => {
                let ty_str = ty.as_ref().map(|t| format!(": {}", t)).unwrap_or_default();
                let val_str = value
                    .as_ref()
                    .map(|v| format!(" = {}", v.to_swift(0)))
                    .unwrap_or_default();
                format!("{}{} {}{}{}", pad, kind.keyword(), name, ty_str, val_str)
            }
            Stmt::Expr(e) => format!("{}{}", pad, e.to_swift(0)),
            Stmt::Return(e) => match e {
                Some(e) => format!("{}return {}", pad, e.to_swift(0)),
                None => format!("{}return", pad),
            },
            Stmt::Assign { target, op, value } => {
                format!("{}{} {} {}", pad, target.to_swift(0), op, value.to_swift(0))
            }
            Stmt::If(s) => s.to_swift(indent),
            Stmt::Switch(s) => s.to_swift(indent),
            Stmt::Break(label) => match label {
                Some(l) => format!("{}break {}", pad, l),
                None => format!("{}break", pad),
            },
            Stmt::Continue(label) => match label {
                Some(l) => format!("{}continue {}", pad, l),
                None => format!("{}continue", pad),
            },
            Stmt::Raw(s) => format!("{}{}", pad, s),
        }
    }
}

/// One condition in an `if`/`while` condition list: either a boolean
/// expression, or an optional-binding clause (`if let x = foo`).
#[derive(Debug, Clone)]
pub enum Condition {
    Expr(Expr),
    OptionalBinding {
        kind: BindingKind,
        name: String,
        value: Expr,
    },
}

impl Condition {
    pub fn expr(e: Expr) -> Condition {
        Condition::Expr(e)
    }

    pub fn let_binding<S: Into<String>>(name: S, value: Expr) -> Condition {
        Condition::OptionalBinding {
            kind: BindingKind::Let,
            name: name.into(),
            value,
        }
    }

    pub fn var_binding<S: Into<String>>(name: S, value: Expr) -> Condition {
        Condition::OptionalBinding {
            kind: BindingKind::Var,
            name: name.into(),
            value,
        }
    }

    pub fn to_swift(&self) -> String {
        match self {
            Condition::Expr(e) => e.to_swift(0),
            Condition::OptionalBinding { kind, name, value } => {
                format!("{} {} = {}", kind.keyword(), name, value.to_swift(0))
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct IfStmt {
    pub conditions: Vec<Condition>,
    pub then_body: Vec<Stmt>,
    pub else_branch: Option<ElseBranch>,
}

#[derive(Debug, Clone)]
pub enum ElseBranch {
    ElseIf(Box<IfStmt>),
    Else(Vec<Stmt>),
}

impl IfStmt {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let cond_str = self
            .conditions
            .iter()
            .map(|c| c.to_swift())
            .collect::<Vec<_>>()
            .join(", ");
        let mut out = format!(
            "{}if {} {{\n{}\n{}}}",
            pad,
            cond_str,
            body_block(&self.then_body, indent + 1),
            pad
        );
        if let Some(branch) = &self.else_branch {
            match branch {
                ElseBranch::Else(stmts) => {
                    out.push_str(&format!(
                        " else {{\n{}\n{}}}",
                        body_block(stmts, indent + 1),
                        pad
                    ));
                }
                ElseBranch::ElseIf(inner) => {
                    let inner_str = inner.to_swift(indent);
                    let trimmed = inner_str.trim_start();
                    out.push_str(&format!(" else {}", trimmed));
                }
            }
        }
        out
    }
}

/// A pattern used in a `case` clause of a `switch`.
#[derive(Debug, Clone)]
pub enum Pattern {
    /// Matches a literal/expression value, e.g. `case 5:` or `case "a":`.
    Value(Expr),
    /// `case let x where ...` style wildcard binding is handled via `EnumCase`
    /// with a single binding when needed; this variant is the plain `_`.
    Wildcard,
    /// `.caseName` or `.caseName(let a, let b)` — the idiomatic way to match
    /// enum / tagged-union cases, optionally destructuring associated values.
    EnumCase {
        name: String,
        bindings: Vec<PatternBinding>,
    },
}

#[derive(Debug, Clone)]
pub struct PatternBinding {
    pub kind: BindingKind,
    pub name: String,
}

impl PatternBinding {
    pub fn let_(name: &str) -> PatternBinding {
        PatternBinding {
            kind: BindingKind::Let,
            name: name.to_string(),
        }
    }

    pub fn var(name: &str) -> PatternBinding {
        PatternBinding {
            kind: BindingKind::Var,
            name: name.to_string(),
        }
    }
}

impl Pattern {
    pub fn value(e: Expr) -> Pattern {
        Pattern::Value(e)
    }

    pub fn wildcard() -> Pattern {
        Pattern::Wildcard
    }

    pub fn enum_case<S: Into<String>>(name: S, bindings: Vec<PatternBinding>) -> Pattern {
        Pattern::EnumCase {
            name: name.into(),
            bindings,
        }
    }

    pub fn to_swift(&self) -> String {
        match self {
            Pattern::Value(e) => e.to_swift(0),
            Pattern::Wildcard => "_".to_string(),
            Pattern::EnumCase { name, bindings } => {
                if bindings.is_empty() {
                    format!(".{}", name)
                } else {
                    let b = bindings
                        .iter()
                        .map(|b| format!("{} {}", b.kind.keyword(), b.name))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(".{}({})", name, b)
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct SwitchCase {
    pub patterns: Vec<Pattern>,
    pub where_clause: Option<Expr>,
    pub body: Vec<Stmt>,
}

impl SwitchCase {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let patterns = self
            .patterns
            .iter()
            .map(|p| p.to_swift())
            .collect::<Vec<_>>()
            .join(", ");
        let where_str = self
            .where_clause
            .as_ref()
            .map(|w| format!(" where {}", w.to_swift(0)))
            .unwrap_or_default();
        format!(
            "{}case {}{}:\n{}",
            pad,
            patterns,
            where_str,
            body_block(&self.body, indent + 1)
        )
    }
}

#[derive(Debug, Clone)]
pub struct SwitchStmt {
    pub subject: Expr,
    pub cases: Vec<SwitchCase>,
    pub default: Option<Vec<Stmt>>,
}

impl SwitchStmt {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let mut out = format!("{}switch {} {{\n", pad, self.subject.to_swift(0));
        let mut case_strs: Vec<String> = self.cases.iter().map(|c| c.to_swift(indent)).collect();
        if let Some(default) = &self.default {
            case_strs.push(format!(
                "{}default:\n{}",
                pad,
                body_block(default, indent + 1)
            ));
        }
        out.push_str(&case_strs.join("\n"));
        out.push('\n');
        out.push_str(&format!("{}}}", pad));
        out
    }
}
