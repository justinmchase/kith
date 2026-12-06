use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let grammar = manifest.join("src/grammar/kith.lang.uff");
    println!("cargo:rerun-if-changed={}", grammar.display());
    println!(
        "cargo:rerun-if-changed={}",
        manifest.join("uffda.jsonc").display()
    );

    let artifacts = manifest.join("bin/ast");
    if artifacts.exists() {
        std::fs::remove_dir_all(&artifacts).expect("clear previous Kith grammar artifacts");
    }

    let status = Command::new("uffda")
        .current_dir(&manifest)
        .args([
            "compile",
            "--config",
            "uffda.jsonc",
            "src/grammar/kith.lang.uff",
        ])
        .status()
        .unwrap_or_else(|error| {
            panic!("kith build requires a released uffda CLI on PATH ({error})")
        });
    if !status.success() {
        panic!("uffda compile failed while embedding the Kith grammar");
    }

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let embedded = out_dir.join("languages.embed.rs");
    uffda_runtime::embed::rust(uffda_runtime::embed::Rust {
        artifact_root: manifest.join("bin/ast"),
        authored_root: None,
        logical_root: String::new(),
        out_file: embedded.clone(),
    })
    .expect("embed compiled Kith grammar artifacts");
    // `native_declaration_0` is one function with every document inline.
    // rustc keeps that whole body live and exceeds a 15GB heap. Each
    // document becomes its own function; the constructors are unchanged.
    let source = std::fs::read_to_string(&embedded).expect("read grammar embed");
    let split = split_embedded_documents(&source);
    std::fs::write(out_dir.join("languages.rs"), split).expect("write split grammar embed");

    embed_fixture_program();
}

/// Move each `DataDocument::from_nodes(...).expect(...)` into its own function.
fn split_embedded_documents(source: &str) -> String {
    let marker = "DataDocument::from_nodes";
    let mut rewritten = String::new();
    let mut helpers = String::new();
    let mut rest = source;
    let mut index = 0usize;
    while let Some(pos) = rest.find(marker) {
        rewritten.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        let Some(call_end) = end_of_call(tail) else {
            panic!("unbalanced DataDocument::from_nodes in grammar embed");
        };
        let mut end = call_end;
        let after = &tail[end..];
        let expect = ".expect(\"embedded data document\")";
        if let Some(stripped) = after.strip_prefix(expect) {
            end += expect.len();
            let _ = stripped;
        }
        let call = &tail[..end];
        let name = format!("embedded_document_{index}");
        helpers.push_str(&format!(
            "fn {name}() -> DataDocument {{\n    {call}\n}}\n\n"
        ));
        rewritten.push_str(&name);
        rewritten.push_str("()");
        rest = &tail[end..];
        index += 1;
    }
    rewritten.push_str(rest);
    if index == 0 {
        panic!("grammar embed did not emit DataDocument::from_nodes");
    }
    rewritten.push('\n');
    rewritten.push_str(&helpers);
    rewritten
}

fn end_of_call(source: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    let open = source.find('(')?;
    let mut index = open;
    let mut depth = 0i32;
    while index < bytes.len() {
        match bytes[index] {
            b'(' => {
                depth += 1;
                index += 1;
            }
            b')' => {
                depth -= 1;
                index += 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            b'"' => index = skip_string(bytes, index)?,
            _ => index += 1,
        }
    }
    None
}

fn skip_string(bytes: &[u8], start: usize) -> Option<usize> {
    let mut index = start + 1;
    while index < bytes.len() {
        if bytes[index] == b'\\' {
            index += 2;
            continue;
        }
        if bytes[index] == b'"' {
            return Some(index + 1);
        }
        index += 1;
    }
    None
}

/// Consumer-shaped embed of one `.kith.ast` so the crate tests can compile the
/// generated native program. The `kith` binary does not `include!` this file.
fn embed_fixture_program() {
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let artifacts = out_dir.join("fixture-ast");
    std::fs::create_dir_all(&artifacts).expect("fixture artifact directory");
    let document = kith_runtime::serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "program": kith_runtime::ast::ping_program(),
    });
    let text = kith_runtime::codec::encode(&document).expect("encode fixture program");
    std::fs::write(artifacts.join("ping.kith.ast"), text).expect("write fixture artifact");
    kith_runtime::embed::rust(kith_runtime::embed::Rust {
        artifact_root: artifacts,
        authored_root: None,
        logical_root: "examples".into(),
        out_file: out_dir.join("kith_programs.rs"),
    })
    .expect("embed fixture Kith program");
}
