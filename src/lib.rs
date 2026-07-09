//! # swiftgen
//!
//! A programmatic Abstract Syntax Tree for a practical subset of Swift, with
//! fluent builders for every node, so you can construct Swift source files
//! from Rust and render them to text.
//!
//! Supported: functions, `if`/`else` (including `if let` optional binding),
//! `switch`/`case` (including enum-case pattern matching with associated
//! value destructuring and `where` clauses), `struct`, `class`, `protocol`,
//! `enum` (tagged unions / algebraic data types), tuples, optionals, and the
//! primitive types `Int`, `UUID`, `Float`, `Double`, and `Bool` (plus
//! `String`, arrays, dictionaries, and custom nominal types).
//!
//! ## Quick example
//!
//! ```
//! use swiftgen::*;
//!
//! let greet = FunctionBuilder::new("greet")
//!     .param(ParamBuilder::new("name", SwiftType::String).build())
//!     .returns(SwiftType::String)
//!     .stmt(Stmt::return_(Some(
//!         Expr::string("Hello, ").binary("+", Expr::id("name")),
//!     )))
//!     .build();
//!
//! let file = SwiftFileBuilder::new()
//!     .import("Foundation")
//!     .function(greet)
//!     .build();
//!
//! println!("{}", file.to_swift_string());
//! ```

mod builders;
mod decl;
mod expr;
mod stmt;
mod types;

pub use builders::*;
pub use decl::*;
pub use expr::*;
pub use stmt::*;
pub use types::*;
