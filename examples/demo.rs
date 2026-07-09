use swiftgen::*;

fn main() {
    let mut file = SwiftFileBuilder::new().import("Foundation");

    // ---------------------------------------------------------------
    // struct with primitive types, a tuple property, and an optional
    // ---------------------------------------------------------------
    let user_struct = StructBuilder::new("User")
        .conforms_to("Identifiable")
        .conforms_to("Codable")
        .property(PropertyBuilder::let_("id", SwiftType::Uuid).build())
        .property(PropertyBuilder::var("age", SwiftType::Int).build())
        .property(PropertyBuilder::var("score", SwiftType::Double).build())
        .property(PropertyBuilder::var("rating", SwiftType::Float).build())
        .property(
            PropertyBuilder::var("isActive", SwiftType::Bool)
                .default(Expr::boolean(true))
                .build(),
        )
        .property(
            PropertyBuilder::var("nickname", SwiftType::String.optional())
                .default(Expr::nil())
                .build(),
        )
        .property(
            PropertyBuilder::var(
                "location",
                SwiftType::tuple(vec![SwiftType::Double, SwiftType::Double]),
            )
            .build(),
        )
        .function(
            FunctionBuilder::new("describe")
                .returns(SwiftType::String)
                .stmt(Stmt::let_binding(
                    "suffix",
                    None,
                    Some(
                        Expr::id("nickname")
                            .dot("map")
                            .call(vec![arg(Expr::raw("{ \" (\\($0))\" }"))])
                            .nil_coalesce(Expr::string("")),
                    ),
                ))
                .stmt(Stmt::return_(Some(
                    Expr::string("User #")
                        .binary("+", Expr::id("id").dot("uuidString"))
                        .binary("+", Expr::id("suffix")),
                )))
                .build(),
        )
        .build();

    // ---------------------------------------------------------------
    // protocol
    // ---------------------------------------------------------------
    let repository_protocol = ProtocolBuilder::new("UserRepository")
        .associated_type("StorageError")
        .property_requirement("count", SwiftType::Int, false)
        .method_requirement(
            FunctionBuilder::new("find")
                .param(ParamBuilder::new("id", SwiftType::Uuid).build())
                .returns(SwiftType::custom("User").optional())
                .throws()
                .build(),
        )
        .build();

    // ---------------------------------------------------------------
    // class implementing the protocol, with if/else + optional binding
    // and a switch statement over an enum
    // ---------------------------------------------------------------
    let find_fn = FunctionBuilder::new("find")
        .param(ParamBuilder::new("id", SwiftType::Uuid).build())
        .returns(SwiftType::custom("User").optional())
        .stmt(Stmt::If(
            IfBuilder::new()
                .let_binding(
                    "match",
                    Expr::id("storage")
                        .dot("first")
                        .call(vec![labeled_arg("where", Expr::raw("{ $0.id == id }"))]),
                )
                .then_stmt(Stmt::return_(Some(Expr::id("match"))))
                .else_body(vec![Stmt::return_(Some(Expr::nil()))])
                .build(),
        ))
        .build();

    let status_switch = FunctionBuilder::new("statusMessage")
        .param(ParamBuilder::new("status", SwiftType::custom("LoadStatus")).build())
        .returns(SwiftType::String)
        .stmt(Stmt::Switch(
            SwitchBuilder::new(Expr::id("status"))
                .case(
                    SwitchCaseBuilder::new()
                        .pattern(Pattern::enum_case("idle", vec![]))
                        .body(vec![Stmt::return_(Some(Expr::string("Idle")))])
                        .build(),
                )
                .case(
                    SwitchCaseBuilder::new()
                        .pattern(Pattern::enum_case(
                            "loading",
                            vec![PatternBinding::let_("progress")],
                        ))
                        .where_clause(Expr::id("progress").binary(">", Expr::double(0.5)))
                        .body(vec![Stmt::return_(Some(Expr::string("Almost there")))])
                        .build(),
                )
                .case(
                    SwitchCaseBuilder::new()
                        .pattern(Pattern::enum_case(
                            "loading",
                            vec![PatternBinding::let_("progress")],
                        ))
                        .body(vec![Stmt::return_(Some(Expr::string("Loading")))])
                        .build(),
                )
                .case(
                    SwitchCaseBuilder::new()
                        .pattern(Pattern::enum_case(
                            "failed",
                            vec![PatternBinding::let_("reason")],
                        ))
                        .body(vec![Stmt::return_(Some(Expr::id("reason")))])
                        .build(),
                )
                .default(vec![Stmt::return_(Some(Expr::string("Unknown")))])
                .build(),
        ))
        .build();

    let repository_class = ClassBuilder::new("InMemoryUserRepository")
        .conforms_to("UserRepository")
        .modifier(Modifier::Final)
        .property(
            PropertyBuilder::var("storage", SwiftType::array(SwiftType::custom("User")))
                .default(Expr::Array(vec![]))
                .build(),
        )
        .property(
            PropertyBuilder::var("count", SwiftType::Int)
                .computed_get(vec![Stmt::return_(Some(Expr::id("storage").dot("count")))])
                .build(),
        )
        .function(find_fn)
        .function(status_switch)
        .build();

    // ---------------------------------------------------------------
    // enum (tagged union) with associated values and a raw-value enum
    // ---------------------------------------------------------------
    let load_status_enum = EnumBuilder::new("LoadStatus")
        .case(EnumCaseBuilder::new("idle").build())
        .case(
            EnumCaseBuilder::new("loading")
                .associated_value(SwiftType::Double)
                .build(),
        )
        .case(
            EnumCaseBuilder::new("failed")
                .labeled_associated_value("reason", SwiftType::String)
                .build(),
        )
        .build();

    let priority_enum = EnumBuilder::new("Priority")
        .raw_type(SwiftType::Int)
        .conforms_to("Comparable")
        .case(EnumCaseBuilder::new("low").raw_value(Expr::int(0)).build())
        .case(
            EnumCaseBuilder::new("medium")
                .raw_value(Expr::int(1))
                .build(),
        )
        .case(EnumCaseBuilder::new("high").raw_value(Expr::int(2)).build())
        .build();

    file = file
        .protocol(repository_protocol)
        .struct_(user_struct)
        .enum_(load_status_enum)
        .enum_(priority_enum)
        .class(repository_class);

    let swift_file = file.build();
    println!("{}", swift_file.to_swift_string());
}
