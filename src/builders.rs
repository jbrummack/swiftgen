//! Fluent builder API for constructing AST nodes.
//!
//! Every builder follows the same shape: `XBuilder::new(...)`, a chain of
//! `.method(...)` calls that each consume and return `self`, and a final
//! `.build()` that produces the plain AST value.

use crate::decl::*;
use crate::expr::{Arg, Expr};
use crate::stmt::*;
use crate::types::SwiftType;

// ---------------------------------------------------------------------
// Param
// ---------------------------------------------------------------------

pub struct ParamBuilder {
    inner: Param,
}

impl ParamBuilder {
    pub fn new<S: Into<String>>(name: S, ty: SwiftType) -> Self {
        Self {
            inner: Param::new(name, ty),
        }
    }

    /// Set a distinct external argument label (default: same as the name).
    pub fn external_name<S: Into<String>>(mut self, name: S) -> Self {
        self.inner.external_name = Some(name.into());
        self
    }

    /// Suppress the argument label at call sites (`_ name: Type`).
    pub fn no_label(mut self) -> Self {
        self.inner.external_name = Some("_".to_string());
        self
    }

    pub fn default(mut self, value: Expr) -> Self {
        self.inner.default = Some(value);
        self
    }

    pub fn inout_(mut self) -> Self {
        self.inner.is_inout = true;
        self
    }

    pub fn build(self) -> Param {
        self.inner
    }
}

// ---------------------------------------------------------------------
// Function
// ---------------------------------------------------------------------

pub struct FunctionBuilder {
    inner: Function,
}

impl FunctionBuilder {
    pub fn new<S: Into<String>>(name: S) -> Self {
        Self {
            inner: Function {
                name: name.into(),
                generics: vec![],
                params: vec![],
                return_type: None,
                body: vec![],
                modifiers: vec![],
                is_throwing: false,
                is_async: false,
                is_body_less: false,
            },
        }
    }

    pub fn generic<S: Into<String>>(mut self, name: S) -> Self {
        self.inner.generics.push(name.into());
        self
    }

    pub fn param(mut self, p: Param) -> Self {
        self.inner.params.push(p);
        self
    }

    pub fn returns(mut self, ty: SwiftType) -> Self {
        self.inner.return_type = Some(ty);
        self
    }

    pub fn modifier(mut self, m: Modifier) -> Self {
        self.inner.modifiers.push(m);
        self
    }

    pub fn throws(mut self) -> Self {
        self.inner.is_throwing = true;
        self
    }

    pub fn is_async(mut self) -> Self {
        self.inner.is_async = true;
        self
    }

    /// Mark this as a body-less requirement (used inside protocols).
    pub fn body_less(mut self) -> Self {
        self.inner.is_body_less = true;
        self
    }

    pub fn stmt(mut self, s: Stmt) -> Self {
        self.inner.body.push(s);
        self
    }

    pub fn body(mut self, stmts: Vec<Stmt>) -> Self {
        self.inner.body = stmts;
        self
    }

    pub fn build(self) -> Function {
        self.inner
    }
}

// ---------------------------------------------------------------------
// Property
// ---------------------------------------------------------------------

pub struct PropertyBuilder {
    inner: Property,
}

impl PropertyBuilder {
    pub fn new<S: Into<String>>(name: S, ty: SwiftType, kind: BindingKind) -> Self {
        Self {
            inner: Property {
                name: name.into(),
                ty,
                kind,
                default: None,
                modifiers: vec![],
                computed_get: None,
                computed_set: None,
            },
        }
    }

    pub fn let_<S: Into<String>>(name: S, ty: SwiftType) -> Self {
        Self::new(name, ty, BindingKind::Let)
    }

    pub fn var<S: Into<String>>(name: S, ty: SwiftType) -> Self {
        Self::new(name, ty, BindingKind::Var)
    }

    pub fn default(mut self, value: Expr) -> Self {
        self.inner.default = Some(value);
        self
    }

    pub fn modifier(mut self, m: Modifier) -> Self {
        self.inner.modifiers.push(m);
        self
    }

    pub fn computed_get(mut self, stmts: Vec<Stmt>) -> Self {
        self.inner.computed_get = Some(stmts);
        self
    }

    pub fn computed_set(mut self, stmts: Vec<Stmt>) -> Self {
        self.inner.computed_set = Some(stmts);
        self
    }

    pub fn build(self) -> Property {
        self.inner
    }
}

// ---------------------------------------------------------------------
// Struct / Class / Extension
// ---------------------------------------------------------------------

pub struct StructBuilder {
    inner: StructDecl,
}

impl StructBuilder {
    pub fn new<S: Into<String>>(name: S) -> Self {
        Self {
            inner: StructDecl {
                name: name.into(),
                generics: vec![],
                conformances: vec![],
                modifiers: vec![],
                properties: vec![],
                functions: vec![],
                nested: vec![],
            },
        }
    }

    pub fn generic<S: Into<String>>(mut self, name: S) -> Self {
        self.inner.generics.push(name.into());
        self
    }

    pub fn conforms_to<S: Into<String>>(mut self, protocol: S) -> Self {
        self.inner.conformances.push(protocol.into());
        self
    }

    pub fn modifier(mut self, m: Modifier) -> Self {
        self.inner.modifiers.push(m);
        self
    }

    pub fn property(mut self, p: Property) -> Self {
        self.inner.properties.push(p);
        self
    }

    pub fn function(mut self, f: Function) -> Self {
        self.inner.functions.push(f);
        self
    }

    pub fn nested(mut self, d: Decl) -> Self {
        self.inner.nested.push(d);
        self
    }

    pub fn build(self) -> StructDecl {
        self.inner
    }
}

pub struct ClassBuilder {
    inner: ClassDecl,
}

impl ClassBuilder {
    pub fn new<S: Into<String>>(name: S) -> Self {
        Self {
            inner: ClassDecl {
                name: name.into(),
                generics: vec![],
                superclass: None,
                conformances: vec![],
                modifiers: vec![],
                properties: vec![],
                functions: vec![],
                nested: vec![],
            },
        }
    }

    pub fn generic<S: Into<String>>(mut self, name: S) -> Self {
        self.inner.generics.push(name.into());
        self
    }

    pub fn inherits<S: Into<String>>(mut self, superclass: S) -> Self {
        self.inner.superclass = Some(superclass.into());
        self
    }

    pub fn conforms_to<S: Into<String>>(mut self, protocol: S) -> Self {
        self.inner.conformances.push(protocol.into());
        self
    }

    pub fn modifier(mut self, m: Modifier) -> Self {
        self.inner.modifiers.push(m);
        self
    }

    pub fn property(mut self, p: Property) -> Self {
        self.inner.properties.push(p);
        self
    }

    pub fn function(mut self, f: Function) -> Self {
        self.inner.functions.push(f);
        self
    }

    pub fn nested(mut self, d: Decl) -> Self {
        self.inner.nested.push(d);
        self
    }

    pub fn build(self) -> ClassDecl {
        self.inner
    }
}

pub struct ExtensionBuilder {
    inner: ExtensionDecl,
}

impl ExtensionBuilder {
    pub fn new<S: Into<String>>(type_name: S) -> Self {
        Self {
            inner: ExtensionDecl {
                type_name: type_name.into(),
                conformances: vec![],
                properties: vec![],
                functions: vec![],
            },
        }
    }

    pub fn conforms_to<S: Into<String>>(mut self, protocol: S) -> Self {
        self.inner.conformances.push(protocol.into());
        self
    }

    pub fn property(mut self, p: Property) -> Self {
        self.inner.properties.push(p);
        self
    }

    pub fn function(mut self, f: Function) -> Self {
        self.inner.functions.push(f);
        self
    }

    pub fn build(self) -> ExtensionDecl {
        self.inner
    }
}

// ---------------------------------------------------------------------
// Protocol
// ---------------------------------------------------------------------

pub struct ProtocolBuilder {
    inner: ProtocolDecl,
}

impl ProtocolBuilder {
    pub fn new<S: Into<String>>(name: S) -> Self {
        Self {
            inner: ProtocolDecl {
                name: name.into(),
                conformances: vec![],
                modifiers: vec![],
                associated_types: vec![],
                property_requirements: vec![],
                method_requirements: vec![],
            },
        }
    }

    pub fn conforms_to<S: Into<String>>(mut self, protocol: S) -> Self {
        self.inner.conformances.push(protocol.into());
        self
    }

    pub fn modifier(mut self, m: Modifier) -> Self {
        self.inner.modifiers.push(m);
        self
    }

    pub fn associated_type<S: Into<String>>(mut self, name: S) -> Self {
        self.inner.associated_types.push(name.into());
        self
    }

    pub fn property_requirement<S: Into<String>>(
        mut self,
        name: S,
        ty: SwiftType,
        settable: bool,
    ) -> Self {
        self.inner.property_requirements.push(ProtocolPropertyReq {
            name: name.into(),
            ty,
            gettable: true,
            settable,
        });
        self
    }

    pub fn method_requirement(mut self, f: Function) -> Self {
        self.inner.method_requirements.push(f);
        self
    }

    pub fn build(self) -> ProtocolDecl {
        self.inner
    }
}

// ---------------------------------------------------------------------
// Enum (tagged union)
// ---------------------------------------------------------------------

pub struct EnumCaseBuilder {
    name: String,
    associated_values: Vec<AssociatedValue>,
    raw_value: Option<Expr>,
}

impl EnumCaseBuilder {
    pub fn new<S: Into<String>>(name: S) -> Self {
        Self {
            name: name.into(),
            associated_values: vec![],
            raw_value: None,
        }
    }

    pub fn associated_value(mut self, ty: SwiftType) -> Self {
        self.associated_values.push(AssociatedValue::unlabeled(ty));
        self
    }

    pub fn labeled_associated_value<S: Into<String>>(mut self, label: S, ty: SwiftType) -> Self {
        self.associated_values
            .push(AssociatedValue::labeled(label, ty));
        self
    }

    pub fn raw_value(mut self, value: Expr) -> Self {
        self.raw_value = Some(value);
        self
    }

    pub fn build(self) -> EnumCase {
        EnumCase {
            name: self.name,
            associated_values: self.associated_values,
            raw_value: self.raw_value,
        }
    }
}

pub struct EnumBuilder {
    inner: EnumDecl,
}

impl EnumBuilder {
    pub fn new<S: Into<String>>(name: S) -> Self {
        Self {
            inner: EnumDecl {
                name: name.into(),
                generics: vec![],
                conformances: vec![],
                modifiers: vec![],
                raw_type: None,
                cases: vec![],
                functions: vec![],
            },
        }
    }

    pub fn generic<S: Into<String>>(mut self, name: S) -> Self {
        self.inner.generics.push(name.into());
        self
    }

    pub fn raw_type(mut self, ty: SwiftType) -> Self {
        self.inner.raw_type = Some(ty);
        self
    }

    pub fn conforms_to<S: Into<String>>(mut self, protocol: S) -> Self {
        self.inner.conformances.push(protocol.into());
        self
    }

    pub fn modifier(mut self, m: Modifier) -> Self {
        self.inner.modifiers.push(m);
        self
    }

    pub fn case(mut self, c: EnumCase) -> Self {
        self.inner.cases.push(c);
        self
    }

    pub fn function(mut self, f: Function) -> Self {
        self.inner.functions.push(f);
        self
    }

    pub fn build(self) -> EnumDecl {
        self.inner
    }
}

// ---------------------------------------------------------------------
// If / Switch
// ---------------------------------------------------------------------

pub struct IfBuilder {
    inner: IfStmt,
}

impl IfBuilder {
    pub fn new() -> Self {
        Self {
            inner: IfStmt {
                conditions: vec![],
                then_body: vec![],
                else_branch: None,
            },
        }
    }

    pub fn condition(mut self, e: Expr) -> Self {
        self.inner.conditions.push(Condition::Expr(e));
        self
    }

    /// `if let name = value { ... }`
    pub fn let_binding<S: Into<String>>(mut self, name: S, value: Expr) -> Self {
        self.inner
            .conditions
            .push(Condition::let_binding(name, value));
        self
    }

    /// `if var name = value { ... }`
    pub fn var_binding<S: Into<String>>(mut self, name: S, value: Expr) -> Self {
        self.inner
            .conditions
            .push(Condition::var_binding(name, value));
        self
    }

    pub fn then(mut self, stmts: Vec<Stmt>) -> Self {
        self.inner.then_body = stmts;
        self
    }

    pub fn then_stmt(mut self, s: Stmt) -> Self {
        self.inner.then_body.push(s);
        self
    }

    pub fn else_body(mut self, stmts: Vec<Stmt>) -> Self {
        self.inner.else_branch = Some(ElseBranch::Else(stmts));
        self
    }

    pub fn else_if(mut self, i: IfStmt) -> Self {
        self.inner.else_branch = Some(ElseBranch::ElseIf(Box::new(i)));
        self
    }

    pub fn build(self) -> IfStmt {
        self.inner
    }
}

impl Default for IfBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct SwitchCaseBuilder {
    patterns: Vec<Pattern>,
    where_clause: Option<Expr>,
    body: Vec<Stmt>,
}

impl SwitchCaseBuilder {
    pub fn new() -> Self {
        Self {
            patterns: vec![],
            where_clause: None,
            body: vec![],
        }
    }

    pub fn pattern(mut self, p: Pattern) -> Self {
        self.patterns.push(p);
        self
    }

    pub fn where_clause(mut self, e: Expr) -> Self {
        self.where_clause = Some(e);
        self
    }

    pub fn body(mut self, stmts: Vec<Stmt>) -> Self {
        self.body = stmts;
        self
    }

    pub fn build(self) -> SwitchCase {
        SwitchCase {
            patterns: self.patterns,
            where_clause: self.where_clause,
            body: self.body,
        }
    }
}

impl Default for SwitchCaseBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct SwitchBuilder {
    subject: Expr,
    cases: Vec<SwitchCase>,
    default: Option<Vec<Stmt>>,
}

impl SwitchBuilder {
    pub fn new(subject: Expr) -> Self {
        Self {
            subject,
            cases: vec![],
            default: None,
        }
    }

    pub fn case(mut self, c: SwitchCase) -> Self {
        self.cases.push(c);
        self
    }

    pub fn default(mut self, stmts: Vec<Stmt>) -> Self {
        self.default = Some(stmts);
        self
    }

    pub fn build(self) -> SwitchStmt {
        SwitchStmt {
            subject: self.subject,
            cases: self.cases,
            default: self.default,
        }
    }
}

// ---------------------------------------------------------------------
// SwiftFile
// ---------------------------------------------------------------------

pub struct SwiftFileBuilder {
    inner: SwiftFile,
}

impl SwiftFileBuilder {
    pub fn new() -> Self {
        Self {
            inner: SwiftFile::default(),
        }
    }

    pub fn import<S: Into<String>>(mut self, module: S) -> Self {
        self.inner.imports.push(module.into());
        self
    }

    pub fn decl(mut self, d: Decl) -> Self {
        self.inner.decls.push(d);
        self
    }

    pub fn function(mut self, f: Function) -> Self {
        self.inner.decls.push(Decl::Function(f));
        self
    }

    pub fn struct_(mut self, s: StructDecl) -> Self {
        self.inner.decls.push(Decl::Struct(s));
        self
    }

    pub fn class(mut self, c: ClassDecl) -> Self {
        self.inner.decls.push(Decl::Class(c));
        self
    }

    pub fn protocol(mut self, p: ProtocolDecl) -> Self {
        self.inner.decls.push(Decl::Protocol(p));
        self
    }

    pub fn enum_(mut self, e: EnumDecl) -> Self {
        self.inner.decls.push(Decl::Enum(e));
        self
    }

    pub fn extension(mut self, e: ExtensionDecl) -> Self {
        self.inner.decls.push(Decl::Extension(e));
        self
    }

    pub fn build(self) -> SwiftFile {
        self.inner
    }
}

impl Default for SwiftFileBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience free function for building call/enum-case arguments.
pub fn arg(value: Expr) -> Arg {
    Arg::bare(value)
}

pub fn labeled_arg<S: Into<String>>(label: S, value: Expr) -> Arg {
    Arg::labeled(label, value)
}
