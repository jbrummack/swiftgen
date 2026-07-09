//! Swift expressions.

/// A function/initializer call argument. `label: value` or bare `value`.
#[derive(Debug, Clone)]
pub struct Arg {
    pub label: Option<String>,
    pub value: Expr,
}

impl Arg {
    pub fn bare(value: Expr) -> Arg {
        Arg { label: None, value }
    }

    pub fn labeled<S: Into<String>>(label: S, value: Expr) -> Arg {
        Arg {
            label: Some(label.into()),
            value,
        }
    }

    pub fn to_swift(&self) -> String {
        match &self.label {
            Some(l) => format!("{}: {}", l, self.value.to_swift(0)),
            None => self.value.to_swift(0),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Expr {
    IntLiteral(i64),
    FloatLiteral(f32),
    DoubleLiteral(f64),
    BoolLiteral(bool),
    StringLiteral(String),
    /// A `UUID` literal, rendered as `UUID(uuidString: "...")!`.
    UuidLiteral(String),
    /// Bare `UUID()`, i.e. a freshly generated UUID.
    UuidNew,
    NilLiteral,
    Identifier(String),
    /// `base.member`
    Member(Box<Expr>, String),
    /// `callee(args...)`
    Call { callee: Box<Expr>, args: Vec<Arg> },
    /// `lhs op rhs`
    Binary {
        op: String,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// prefix (`!x`) or postfix (`x!`) unary operator
    Unary {
        op: String,
        operand: Box<Expr>,
        prefix: bool,
    },
    /// `(a, b, c)`
    Tuple(Vec<Expr>),
    /// `[a, b, c]`
    Array(Vec<Expr>),
    /// `[k1: v1, k2: v2]`
    Dictionary(Vec<(Expr, Expr)>),
    /// `cond ? then : else`
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    /// `expr!`
    ForceUnwrap(Box<Expr>),
    /// `expr?`
    OptionalChain(Box<Expr>),
    /// `lhs ?? rhs`
    NilCoalesce { lhs: Box<Expr>, rhs: Box<Expr> },
    /// `.caseName` or `.caseName(args...)`, Swift's implicit-member/enum-case shorthand.
    EnumCase { case: String, args: Vec<Arg> },
    /// Escape hatch for anything not modeled explicitly.
    Raw(String),
}

impl Expr {
    pub fn id<S: Into<String>>(name: S) -> Expr {
        Expr::Identifier(name.into())
    }

    pub fn int(v: i64) -> Expr {
        Expr::IntLiteral(v)
    }

    pub fn float(v: f32) -> Expr {
        Expr::FloatLiteral(v)
    }

    pub fn double(v: f64) -> Expr {
        Expr::DoubleLiteral(v)
    }

    pub fn boolean(v: bool) -> Expr {
        Expr::BoolLiteral(v)
    }

    pub fn string<S: Into<String>>(v: S) -> Expr {
        Expr::StringLiteral(v.into())
    }

    pub fn uuid<S: Into<String>>(v: S) -> Expr {
        Expr::UuidLiteral(v.into())
    }

    pub fn uuid_new() -> Expr {
        Expr::UuidNew
    }

    pub fn nil() -> Expr {
        Expr::NilLiteral
    }

    pub fn raw<S: Into<String>>(s: S) -> Expr {
        Expr::Raw(s.into())
    }

    /// `self.member` / `expr.member`
    pub fn dot<S: Into<String>>(self, member: S) -> Expr {
        Expr::Member(Box::new(self), member.into())
    }

    /// `self(args...)`
    pub fn call(self, args: Vec<Arg>) -> Expr {
        Expr::Call {
            callee: Box::new(self),
            args,
        }
    }

    pub fn binary<S: Into<String>>(self, op: S, rhs: Expr) -> Expr {
        Expr::Binary {
            op: op.into(),
            lhs: Box::new(self),
            rhs: Box::new(rhs),
        }
    }

    pub fn force_unwrap(self) -> Expr {
        Expr::ForceUnwrap(Box::new(self))
    }

    pub fn optional_chain(self) -> Expr {
        Expr::OptionalChain(Box::new(self))
    }

    pub fn nil_coalesce(self, rhs: Expr) -> Expr {
        Expr::NilCoalesce {
            lhs: Box::new(self),
            rhs: Box::new(rhs),
        }
    }

    pub fn to_swift(&self, _indent: usize) -> String {
        match self {
            Expr::IntLiteral(v) => v.to_string(),
            Expr::FloatLiteral(v) => format!("{}", v),
            Expr::DoubleLiteral(v) => format!("{}", v),
            Expr::BoolLiteral(v) => v.to_string(),
            Expr::StringLiteral(v) => format!("\"{}\"", escape_swift_string(v)),
            Expr::UuidLiteral(v) => format!("UUID(uuidString: \"{}\")!", v),
            Expr::UuidNew => "UUID()".to_string(),
            Expr::NilLiteral => "nil".to_string(),
            Expr::Identifier(name) => name.clone(),
            Expr::Member(base, name) => format!("{}.{}", base.to_swift(0), name),
            Expr::Call { callee, args } => {
                let args_str = args
                    .iter()
                    .map(|a| a.to_swift())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{}({})", callee.to_swift(0), args_str)
            }
            Expr::Binary { op, lhs, rhs } => {
                format!("{} {} {}", lhs.to_swift(0), op, rhs.to_swift(0))
            }
            Expr::Unary {
                op,
                operand,
                prefix,
            } => {
                if *prefix {
                    format!("{}{}", op, operand.to_swift(0))
                } else {
                    format!("{}{}", operand.to_swift(0), op)
                }
            }
            Expr::Tuple(items) => format!(
                "({})",
                items
                    .iter()
                    .map(|e| e.to_swift(0))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Expr::Array(items) => format!(
                "[{}]",
                items
                    .iter()
                    .map(|e| e.to_swift(0))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Expr::Dictionary(pairs) => {
                if pairs.is_empty() {
                    "[:]".to_string()
                } else {
                    format!(
                        "[{}]",
                        pairs
                            .iter()
                            .map(|(k, v)| format!("{}: {}", k.to_swift(0), v.to_swift(0)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                }
            }
            Expr::Ternary {
                cond,
                then_expr,
                else_expr,
            } => format!(
                "{} ? {} : {}",
                cond.to_swift(0),
                then_expr.to_swift(0),
                else_expr.to_swift(0)
            ),
            Expr::ForceUnwrap(e) => format!("{}!", e.to_swift(0)),
            Expr::OptionalChain(e) => format!("{}?", e.to_swift(0)),
            Expr::NilCoalesce { lhs, rhs } => {
                format!("{} ?? {}", lhs.to_swift(0), rhs.to_swift(0))
            }
            Expr::EnumCase { case, args } => {
                if args.is_empty() {
                    format!(".{}", case)
                } else {
                    let args_str = args
                        .iter()
                        .map(|a| a.to_swift())
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(".{}({})", case, args_str)
                }
            }
            Expr::Raw(s) => s.clone(),
        }
    }
}

fn escape_swift_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}
