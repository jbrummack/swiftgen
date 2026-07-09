//! Top-level and member declarations: functions, structs, classes, protocols,
//! enums (tagged unions), and extensions.

use crate::expr::Expr;
use crate::stmt::{BindingKind, Stmt, body_block};
use crate::types::SwiftType;

fn ind(n: usize) -> String {
    "    ".repeat(n)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    Public,
    Private,
    Fileprivate,
    Internal,
    Open,
    Static,
    Final,
    Override,
    Mutating,
}
impl AsRef<str> for Modifier {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl Modifier {
    fn as_str(self) -> &'static str {
        match self {
            Modifier::Public => "public",
            Modifier::Private => "private",
            Modifier::Fileprivate => "fileprivate",
            Modifier::Internal => "internal",
            Modifier::Open => "open",
            Modifier::Static => "static",
            Modifier::Final => "final",
            Modifier::Override => "override",
            Modifier::Mutating => "mutating",
        }
    }
}

fn modifiers_prefix(mods: &[Modifier]) -> String {
    if mods.is_empty() {
        String::new()
    } else {
        format!(
            "{} ",
            mods.iter()
                .map(|m| m.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}

fn generics_suffix(generics: &[String]) -> String {
    if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    }
}

fn conformance_suffix(conformances: &[String]) -> String {
    if conformances.is_empty() {
        String::new()
    } else {
        format!(": {}", conformances.join(", "))
    }
}

/// A function/method parameter.
#[derive(Debug, Clone)]
pub struct Param {
    /// The external (argument label) name. `None` means the label equals
    /// `name` (Swift's default). `Some("_")` means no label at the call site.
    pub external_name: Option<String>,
    pub name: String,
    pub ty: SwiftType,
    pub default: Option<Expr>,
    pub is_inout: bool,
}

impl Param {
    pub fn new<S: Into<String>>(name: S, ty: SwiftType) -> Param {
        Param {
            external_name: None,
            name: name.into(),
            ty,
            default: None,
            is_inout: false,
        }
    }

    pub fn to_swift(&self) -> String {
        let label_part = match &self.external_name {
            None => String::new(),
            Some(ext) if ext == "_" => "_ ".to_string(),
            Some(ext) => format!("{} ", ext),
        };
        let inout_str = if self.is_inout { "inout " } else { "" };
        let default_str = self
            .default
            .as_ref()
            .map(|d| format!(" = {}", d.to_swift(0)))
            .unwrap_or_default();
        format!(
            "{}{}: {}{}{}",
            label_part, self.name, inout_str, self.ty, default_str
        )
    }
}

/// A function or method declaration.
#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub generics: Vec<String>,
    pub params: Vec<Param>,
    pub return_type: Option<SwiftType>,
    pub body: Vec<Stmt>,
    pub modifiers: Vec<Modifier>,
    pub is_throwing: bool,
    pub is_async: bool,
    /// True for protocol requirements: emits the signature with no `{ }` body.
    pub is_body_less: bool,
}

impl Function {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let mods = modifiers_prefix(&self.modifiers);
        let generics = generics_suffix(&self.generics);
        let params = self
            .params
            .iter()
            .map(|p| p.to_swift())
            .collect::<Vec<_>>()
            .join(", ");
        let async_str = if self.is_async { " async" } else { "" };
        let throws_str = if self.is_throwing { " throws" } else { "" };
        let ret_str = self
            .return_type
            .as_ref()
            .map(|t| format!(" -> {}", t))
            .unwrap_or_default();
        let sig = format!(
            "{}{}func {}{}({}){}{}{}",
            pad, mods, self.name, generics, params, async_str, throws_str, ret_str
        );
        if self.is_body_less {
            sig
        } else {
            format!(
                "{} {{\n{}\n{}}}",
                sig,
                body_block(&self.body, indent + 1),
                pad
            )
        }
    }
}

/// A stored or computed property.
#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub ty: SwiftType,
    pub kind: BindingKind,
    pub default: Option<Expr>,
    pub modifiers: Vec<Modifier>,
    /// If set, this is a computed property with the given `get` body.
    pub computed_get: Option<Vec<Stmt>>,
    /// Optional `set` body; only meaningful alongside `computed_get`.
    pub computed_set: Option<Vec<Stmt>>,
}

impl Property {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let mods = modifiers_prefix(&self.modifiers);
        let kw = match self.kind {
            BindingKind::Let => "let",
            BindingKind::Var => "var",
        };
        if let Some(getter) = &self.computed_get {
            let mut out = format!(
                "{}{}{} {}: {} {{\n{}get {{\n{}\n{}}}",
                pad,
                mods,
                kw,
                self.name,
                self.ty,
                ind(indent + 1),
                body_block(getter, indent + 2),
                ind(indent + 1)
            );
            if let Some(setter) = &self.computed_set {
                out.push_str(&format!(
                    "\n{}set {{\n{}\n{}}}",
                    ind(indent + 1),
                    body_block(setter, indent + 2),
                    ind(indent + 1)
                ));
            }
            out.push_str(&format!("\n{}}}", pad));
            out
        } else {
            let default_str = self
                .default
                .as_ref()
                .map(|d| format!(" = {}", d.to_swift(0)))
                .unwrap_or_default();
            format!(
                "{}{}{} {}: {}{}",
                pad, mods, kw, self.name, self.ty, default_str
            )
        }
    }
}

/// A `struct` declaration. Struct members and (tuple-typed) properties give
/// you Swift tuples "for free" — declare a property with `SwiftType::tuple(..)`.
#[derive(Debug, Clone)]
pub struct StructDecl {
    pub name: String,
    pub generics: Vec<String>,
    pub conformances: Vec<String>,
    pub modifiers: Vec<Modifier>,
    pub properties: Vec<Property>,
    pub functions: Vec<Function>,
    pub nested: Vec<Decl>,
}

impl StructDecl {
    pub fn to_swift(&self, indent: usize) -> String {
        render_nominal_body(
            indent,
            &modifiers_prefix(&self.modifiers),
            "struct",
            &self.name,
            &generics_suffix(&self.generics),
            &conformance_suffix(&self.conformances),
            &self.properties,
            &self.functions,
            &self.nested,
        )
    }
}

/// A `class` declaration.
#[derive(Debug, Clone)]
pub struct ClassDecl {
    pub name: String,
    pub generics: Vec<String>,
    pub superclass: Option<String>,
    pub conformances: Vec<String>,
    pub modifiers: Vec<Modifier>,
    pub properties: Vec<Property>,
    pub functions: Vec<Function>,
    pub nested: Vec<Decl>,
}

impl ClassDecl {
    pub fn to_swift(&self, indent: usize) -> String {
        let mut inheritance: Vec<String> = Vec::new();
        if let Some(sup) = &self.superclass {
            inheritance.push(sup.clone());
        }
        inheritance.extend(self.conformances.iter().cloned());
        render_nominal_body(
            indent,
            &modifiers_prefix(&self.modifiers),
            "class",
            &self.name,
            &generics_suffix(&self.generics),
            &conformance_suffix(&inheritance),
            &self.properties,
            &self.functions,
            &self.nested,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn render_nominal_body(
    indent: usize,
    mods: &str,
    keyword: &str,
    name: &str,
    generics: &str,
    conformances: &str,
    properties: &[Property],
    functions: &[Function],
    nested: &[Decl],
) -> String {
    let pad = ind(indent);
    let mut parts: Vec<String> = Vec::new();
    for p in properties {
        parts.push(p.to_swift(indent + 1));
    }
    for n in nested {
        parts.push(n.to_swift(indent + 1));
    }
    for f in functions {
        parts.push(f.to_swift(indent + 1));
    }
    let body = parts.join("\n\n");
    format!(
        "{}{}{} {}{}{} {{\n{}\n{}}}",
        pad, mods, keyword, name, generics, conformances, body, pad
    )
}

/// A protocol property requirement, e.g. `var name: String { get set }`.
#[derive(Debug, Clone)]
pub struct ProtocolPropertyReq {
    pub name: String,
    pub ty: SwiftType,
    pub gettable: bool,
    pub settable: bool,
}

impl ProtocolPropertyReq {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let accessors = if self.settable {
            "{ get set }"
        } else {
            "{ get }"
        };
        let _ = self.gettable; // gettable is always true for a valid requirement
        format!("{}var {}: {} {}", pad, self.name, self.ty, accessors)
    }
}

/// A `protocol` declaration.
#[derive(Debug, Clone)]
pub struct ProtocolDecl {
    pub name: String,
    pub conformances: Vec<String>,
    pub modifiers: Vec<Modifier>,
    pub associated_types: Vec<String>,
    pub property_requirements: Vec<ProtocolPropertyReq>,
    /// Method requirements — these render with no body, regardless of
    /// `is_body_less`, since the enclosing context makes that true implicitly.
    pub method_requirements: Vec<Function>,
}

impl ProtocolDecl {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let mods = modifiers_prefix(&self.modifiers);
        let conf = conformance_suffix(&self.conformances);
        let mut parts: Vec<String> = Vec::new();
        for at in &self.associated_types {
            parts.push(format!("{}associatedtype {}", ind(indent + 1), at));
        }
        for p in &self.property_requirements {
            parts.push(p.to_swift(indent + 1));
        }
        for m in &self.method_requirements {
            let mut m = m.clone();
            m.is_body_less = true;
            parts.push(m.to_swift(indent + 1));
        }
        let body = parts.join("\n");
        format!(
            "{}{}protocol {}{} {{\n{}\n{}}}",
            pad, mods, self.name, conf, body, pad
        )
    }
}

/// One associated value slot in a tagged-union (`enum`) case, e.g.
/// `case success(value: Int)`.
#[derive(Debug, Clone)]
pub struct AssociatedValue {
    pub label: Option<String>,
    pub ty: SwiftType,
}

impl AssociatedValue {
    pub fn unlabeled(ty: SwiftType) -> AssociatedValue {
        AssociatedValue { label: None, ty }
    }

    pub fn labeled<S: Into<String>>(label: S, ty: SwiftType) -> AssociatedValue {
        AssociatedValue {
            label: Some(label.into()),
            ty,
        }
    }
}

/// A single `case` of an `enum`. Supports both tagged-union style
/// (`case success(String)`) and raw-value style (`case ok = "OK"`).
#[derive(Debug, Clone)]
pub struct EnumCase {
    pub name: String,
    pub associated_values: Vec<AssociatedValue>,
    pub raw_value: Option<Expr>,
}

impl EnumCase {
    pub fn simple<S: Into<String>>(name: S) -> EnumCase {
        EnumCase {
            name: name.into(),
            associated_values: vec![],
            raw_value: None,
        }
    }

    pub fn with_associated_values<S: Into<String>>(
        name: S,
        values: Vec<AssociatedValue>,
    ) -> EnumCase {
        EnumCase {
            name: name.into(),
            associated_values: values,
            raw_value: None,
        }
    }

    pub fn with_raw_value<S: Into<String>>(name: S, raw_value: Expr) -> EnumCase {
        EnumCase {
            name: name.into(),
            associated_values: vec![],
            raw_value: Some(raw_value),
        }
    }

    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        if !self.associated_values.is_empty() {
            let vals = self
                .associated_values
                .iter()
                .map(|av| match &av.label {
                    Some(l) => format!("{}: {}", l, av.ty),
                    None => format!("{}", av.ty),
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}case {}({})", pad, self.name, vals)
        } else if let Some(raw) = &self.raw_value {
            format!("{}case {} = {}", pad, self.name, raw.to_swift(0))
        } else {
            format!("{}case {}", pad, self.name)
        }
    }
}

/// An `enum` declaration — Swift's tagged union / algebraic data type.
#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub name: String,
    pub generics: Vec<String>,
    pub conformances: Vec<String>,
    pub modifiers: Vec<Modifier>,
    /// Raw-value backing type, e.g. `String` or `Int`, for `enum X: String`.
    pub raw_type: Option<SwiftType>,
    pub cases: Vec<EnumCase>,
    pub functions: Vec<Function>,
}

impl EnumDecl {
    pub fn to_swift(&self, indent: usize) -> String {
        let pad = ind(indent);
        let mods = modifiers_prefix(&self.modifiers);
        let generics = generics_suffix(&self.generics);
        let mut inheritance: Vec<String> = Vec::new();
        if let Some(rt) = &self.raw_type {
            inheritance.push(rt.to_string());
        }
        inheritance.extend(self.conformances.iter().cloned());
        let conf = conformance_suffix(&inheritance);

        let mut parts: Vec<String> = Vec::new();
        for c in &self.cases {
            parts.push(c.to_swift(indent + 1));
        }
        for f in &self.functions {
            parts.push(f.to_swift(indent + 1));
        }
        let body = parts.join("\n");
        format!(
            "{}{}enum {}{}{} {{\n{}\n{}}}",
            pad, mods, self.name, generics, conf, body, pad
        )
    }
}

/// An `extension` on an existing type.
#[derive(Debug, Clone)]
pub struct ExtensionDecl {
    pub type_name: String,
    pub conformances: Vec<String>,
    pub properties: Vec<Property>,
    pub functions: Vec<Function>,
}

impl ExtensionDecl {
    pub fn to_swift(&self, indent: usize) -> String {
        render_nominal_body(
            indent,
            "",
            "extension",
            &self.type_name,
            "",
            &conformance_suffix(&self.conformances),
            &self.properties,
            &self.functions,
            &[],
        )
    }
}

/// Any top-level or nested declaration.
#[derive(Debug, Clone)]
pub enum Decl {
    Function(Function),
    Struct(StructDecl),
    Class(ClassDecl),
    Protocol(ProtocolDecl),
    Enum(EnumDecl),
    Extension(ExtensionDecl),
}

impl Decl {
    pub fn to_swift(&self, indent: usize) -> String {
        match self {
            Decl::Function(f) => f.to_swift(indent),
            Decl::Struct(s) => s.to_swift(indent),
            Decl::Class(c) => c.to_swift(indent),
            Decl::Protocol(p) => p.to_swift(indent),
            Decl::Enum(e) => e.to_swift(indent),
            Decl::Extension(e) => e.to_swift(indent),
        }
    }
}

/// A full `.swift` source file: an import list plus top-level declarations.
#[derive(Debug, Clone, Default)]
pub struct SwiftFile {
    pub imports: Vec<String>,
    pub decls: Vec<Decl>,
}

impl SwiftFile {
    pub fn to_swift_string(&self) -> String {
        let mut out = String::new();
        for imp in &self.imports {
            out.push_str(&format!("import {}\n", imp));
        }
        if !self.imports.is_empty() {
            out.push('\n');
        }
        let decls: Vec<String> = self.decls.iter().map(|d| d.to_swift(0)).collect();
        out.push_str(&decls.join("\n\n"));
        out.push('\n');
        out
    }
}
