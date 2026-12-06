include!(concat!(env!("OUT_DIR"), "/kith_programs.rs"));

#[test]
// req:runtime-008
fn req_runtime_008_native_program_matches_original_ast() {
    let programs = native_programs();
    assert_eq!(programs.len(), 1);
    let (path, program) = &programs[0];
    assert_eq!(*path, "examples/ping.kith");
    let codec = PROGRAMS
        .iter()
        .find(|(item, _)| item == path)
        .map(|(_, codec)| *codec)
        .expect("original AST");
    assert!(
        codec.contains("Ping"),
        "original artifact must keep the program text"
    );
    let loaded = kith_runtime::artifact::program_from_artifact(codec).expect("decode original AST");
    assert_eq!(program, &loaded);
    assert_eq!(program.scene("Main").unwrap().root.component, "Ping");
    assert!(program.component("Child").is_some());
}

#[test]
// req:runtime-008
fn req_runtime_008_grammar_embed_keeps_ast_and_native_declarations() {
    let generated = include_str!(concat!(env!("OUT_DIR"), "/languages.embed.rs"));
    assert!(
        generated.contains("pub const DECLARATIONS"),
        "original grammar AST table missing"
    );
    assert!(
        generated.contains("include_str!"),
        "original grammar AST must stay embedded"
    );
    assert!(
        generated.contains("fn native_declarations("),
        "native declaration table missing"
    );
    assert!(
        generated.contains("fn native_declaration_0("),
        "native declaration constructor missing"
    );
    assert!(
        generated.contains("DataDocument::from_nodes"),
        "native ModuleDeclaration construction missing"
    );
    assert!(
        generated.contains("kith.lang.uff"),
        "logical grammar path missing"
    );
    assert!(
        !generated.contains("embed-languages"),
        "product grammar feature must stay out of the embed"
    );
}
