use swiftgen::*;

#[test]
fn renders_primitive_types() {
    assert_eq!(SwiftType::Int.to_string(), "Int");
    assert_eq!(SwiftType::Uuid.to_string(), "UUID");
    assert_eq!(SwiftType::Float.to_string(), "Float");
    assert_eq!(SwiftType::Double.to_string(), "Double");
    assert_eq!(SwiftType::Bool.to_string(), "Bool");
    assert_eq!(SwiftType::Int.optional().to_string(), "Int?");
    assert_eq!(
        SwiftType::tuple(vec![SwiftType::Int, SwiftType::String]).to_string(),
        "(Int, String)"
    );
    assert_eq!(SwiftType::array(SwiftType::Int).to_string(), "[Int]");
}

#[test]
fn renders_uuid_literal() {
    let e = Expr::uuid("123e4567-e89b-12d3-a456-426614174000");
    assert_eq!(
        e.to_swift(0),
        "UUID(uuidString: \"123e4567-e89b-12d3-a456-426614174000\")!"
    );
}

#[test]
fn renders_function_with_params_and_return() {
    let f = FunctionBuilder::new("add")
        .param(ParamBuilder::new("a", SwiftType::Int).build())
        .param(ParamBuilder::new("b", SwiftType::Int).build())
        .returns(SwiftType::Int)
        .stmt(Stmt::return_(Some(
            Expr::id("a").binary("+", Expr::id("b")),
        )))
        .build();

    let expected = "func add(a: Int, b: Int) -> Int {\n    return a + b\n}";
    assert_eq!(f.to_swift(0), expected);
}

#[test]
fn renders_if_else_with_optional_binding() {
    let stmt = IfBuilder::new()
        .let_binding("value", Expr::id("maybeValue"))
        .then_stmt(Stmt::return_(Some(Expr::id("value"))))
        .else_body(vec![Stmt::return_(Some(Expr::int(0)))])
        .build();

    let expected = "if let value = maybeValue {\n    return value\n} else {\n    return 0\n}";
    assert_eq!(stmt.to_swift(0), expected);
}

#[test]
fn renders_switch_over_enum_case() {
    let stmt = SwitchBuilder::new(Expr::id("result"))
        .case(
            SwitchCaseBuilder::new()
                .pattern(Pattern::enum_case(
                    "success",
                    vec![PatternBinding::let_("value")],
                ))
                .body(vec![Stmt::return_(Some(Expr::id("value")))])
                .build(),
        )
        .case(
            SwitchCaseBuilder::new()
                .pattern(Pattern::enum_case(
                    "failure",
                    vec![PatternBinding::let_("error")],
                ))
                .body(vec![Stmt::return_(None)])
                .build(),
        )
        .build();

    let expected = "switch result {\ncase .success(let value):\n    return value\ncase .failure(let error):\n    return\n}";
    assert_eq!(stmt.to_swift(0), expected);
}

#[test]
fn renders_struct_with_tuple_and_optional_members() {
    let s = StructBuilder::new("Point3D")
        .property(PropertyBuilder::let_("id", SwiftType::Uuid).build())
        .property(
            PropertyBuilder::var(
                "coords",
                SwiftType::tuple(vec![
                    SwiftType::Double,
                    SwiftType::Double,
                    SwiftType::Double,
                ]),
            )
            .build(),
        )
        .property(PropertyBuilder::var("label", SwiftType::String.optional()).build())
        .build();

    let out = s.to_swift(0);
    assert!(out.starts_with("struct Point3D {"));
    assert!(out.contains("let id: UUID"));
    assert!(out.contains("var coords: (Double, Double, Double)"));
    assert!(out.contains("var label: String?"));
}

#[test]
fn renders_enum_with_associated_values() {
    let e = EnumBuilder::new("Shape")
        .case(
            EnumCaseBuilder::new("circle")
                .labeled_associated_value("radius", SwiftType::Double)
                .build(),
        )
        .case(
            EnumCaseBuilder::new("rectangle")
                .associated_value(SwiftType::Double)
                .associated_value(SwiftType::Double)
                .build(),
        )
        .build();

    let out = e.to_swift(0);
    assert!(out.contains("case circle(radius: Double)"));
    assert!(out.contains("case rectangle(Double, Double)"));
}

#[test]
fn renders_protocol_requirements() {
    let p = ProtocolBuilder::new("Greeter")
        .property_requirement("name", SwiftType::String, false)
        .method_requirement(
            FunctionBuilder::new("greet")
                .returns(SwiftType::String)
                .build(),
        )
        .build();

    let out = p.to_swift(0);
    assert!(out.contains("var name: String { get }"));
    assert!(out.contains("func greet() -> String"));
    assert!(!out.contains("greet() -> String {"));
}

#[test]
fn renders_class_with_inheritance() {
    let c = ClassBuilder::new("Dog")
        .inherits("Animal")
        .conforms_to("CustomStringConvertible")
        .property(PropertyBuilder::let_("name", SwiftType::String).build())
        .build();

    let out = c.to_swift(0);
    assert!(out.starts_with("class Dog: Animal, CustomStringConvertible {"));
}
