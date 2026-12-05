use crate::ast::Program;
use crate::codec::encode;
use crate::doc::{self, Doc};
use crate::error::Error;
use crate::interpreter::World;
use crate::parse::{artifact_document, load_program, parse_file};
use serde_json::Value as Json;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Command {
    Parse {
        path: PathBuf,
    },
    Check {
        path: PathBuf,
    },
    Compile {
        path: PathBuf,
    },
    Run {
        path: PathBuf,
        message: Option<Doc>,
        argv: Vec<String>,
    },
    Test {
        path: PathBuf,
        name: Option<String>,
        categories: Vec<String>,
    },
    Version,
}

pub struct RunResult {
    pub text: String,
    pub code: u8,
}

pub fn parse_args(args: &[String]) -> Result<Command, Error> {
    let mut args = args.iter().skip(1);
    let command = args
        .next()
        .ok_or_else(|| Error::new("usage: kith <parse|check|compile|run|test> <file>"))?;
    match command.as_str() {
        "--version" | "-V" => Ok(Command::Version),
        "parse" | "check" | "compile" => {
            let path = args
                .next()
                .ok_or_else(|| Error::new(format!("usage: kith {command} <file>")))?;
            let path = PathBuf::from(path);
            Ok(match command.as_str() {
                "parse" => Command::Parse { path },
                "check" => Command::Check { path },
                "compile" => Command::Compile { path },
                _ => unreachable!(),
            })
        }
        "run" => {
            let mut path = None;
            let mut message = None;
            let mut argv = Vec::new();
            while let Some(arg) = args.next() {
                if arg == "--message" {
                    let value = args
                        .next()
                        .ok_or_else(|| Error::new("kith run --message needs JSON"))?;
                    message = Some(message_document(value)?);
                } else if arg == "--" {
                    argv.extend(args.cloned());
                    break;
                } else if path.is_none() {
                    path = Some(PathBuf::from(arg));
                } else {
                    argv.push(arg.clone());
                }
            }
            Ok(Command::Run {
                path: path.ok_or_else(|| Error::new("usage: kith run <file> [--message JSON]"))?,
                message,
                argv,
            })
        }
        "test" => {
            let mut path = None;
            let mut name = None;
            let mut categories = Vec::new();
            while let Some(arg) = args.next() {
                if arg == "--category" {
                    let value = args
                        .next()
                        .ok_or_else(|| Error::new("kith test --category needs a value"))?;
                    categories.push(value.clone());
                } else if path.is_none() {
                    path = Some(PathBuf::from(arg));
                } else if name.is_none() && !arg.starts_with('-') {
                    name = Some(arg.clone());
                } else {
                    return Err(Error::new(
                        "usage: kith test <file> [Name] [--category Category]...",
                    ));
                }
            }
            Ok(Command::Test {
                path: path.ok_or_else(|| {
                    Error::new("usage: kith test <file> [Name] [--category Category]...")
                })?,
                name,
                categories,
            })
        }
        other => Err(Error::new(format!(
            "unknown command {other}; expected parse, check, compile, run, or test"
        ))),
    }
}

pub fn run(command: Command) -> Result<RunResult, Error> {
    match command {
        Command::Version => Ok(RunResult {
            text: format!("{}\n", env!("CARGO_PKG_VERSION")),
            code: 0,
        }),
        Command::Parse { path } => {
            let program = parse_file(&path)?;
            let tree =
                serde_json::to_value(&program).map_err(|error| Error::new(error.to_string()))?;
            Ok(RunResult {
                text: encode(&tree)?,
                code: 0,
            })
        }
        Command::Check { path } => {
            let program = load_program(&path)?;
            World::check(&program)?;
            Ok(RunResult {
                text: "ok\n".into(),
                code: 0,
            })
        }
        Command::Compile { path } => {
            let program = load_program(&path)?;
            World::check(&program)?;
            let out = artifact_path(&path);
            let document = artifact_document(&program);
            std::fs::write(&out, encode(&document)?)
                .map_err(|error| Error::new(error.to_string()))?;
            Ok(RunResult {
                text: format!("{}\n", out.display()),
                code: 0,
            })
        }
        Command::Run {
            path,
            message,
            argv,
        } => {
            let program = load_program(&path)?;
            run_program(program, message, argv)
        }
        Command::Test {
            path,
            name,
            categories,
        } => run_tests(load_program(&path)?, name.as_deref(), &categories),
    }
}

pub fn run_program(
    program: Program,
    message: Option<Doc>,
    argv: Vec<String>,
) -> Result<RunResult, Error> {
    let mut world = World::live(program)?;
    world.set_argv(argv);
    if let Some(message) = message {
        world.inject_document(message)?;
    }
    finish(&mut world)?;
    let text = if world.suppress_result() {
        String::new()
    } else {
        doc::encode(&world.result_document())?
    };
    Ok(RunResult {
        text,
        code: world.exit_code().unwrap_or(0),
    })
}

fn run_tests(
    program: Program,
    name: Option<&str>,
    categories: &[String],
) -> Result<RunResult, Error> {
    let prepared = World::prepare(program)?;
    let (selected, skipped) = prepared.select_test_scenes(name, categories);
    let mut lines = Vec::new();
    let mut failed = 0u32;
    for (scene, reason) in &skipped {
        lines.push(format!("skip {} ({reason})", scene.name));
    }
    if selected.is_empty() && skipped.is_empty() {
        return Err(Error::new("no test scenes selected"));
    }
    for scene in selected {
        if !scene.parameters.is_empty() || scene.metadata.contains_key("Use") {
            lines.push(format!("skip {} (fixture runner pending)", scene.name));
            continue;
        }
        match run_one_test(&prepared, &scene.name) {
            Ok(()) => lines.push(format!("ok {}", scene.name)),
            Err(error) => {
                failed += 1;
                lines.push(format!("fail {} ({})", scene.name, error.message));
            }
        }
    }
    let code = if failed == 0 { 0 } else { 1 };
    lines.push(if failed == 0 {
        "ok".into()
    } else {
        format!("{failed} failed")
    });
    Ok(RunResult {
        text: format!("{}\n", lines.join("\n")),
        code,
    })
}

fn run_one_test(program: &Program, scene_name: &str) -> Result<(), Error> {
    let mut world = World::start_scene(program.clone(), scene_name)?;
    finish(&mut world)?;
    if !world.completed(world.root_id()) {
        return Err(Error::new("test did not complete"));
    }
    if !completion_ok(world.completion(world.root_id())) {
        return Err(Error::new("complete { ok: false }"));
    }
    Ok(())
}

fn completion_ok(value: Option<&Json>) -> bool {
    match value {
        None | Some(Json::Null) => true,
        Some(Json::Object(map)) => map.get("ok") != Some(&Json::Bool(false)),
        Some(_) => true,
    }
}

/// JSON when the text is JSON. A data codec record otherwise, so a symbol
/// message is `[s"Ping" 7]`.
fn message_document(text: &str) -> Result<Doc, Error> {
    match serde_json::from_str::<Json>(text) {
        Ok(json) => doc::from_json(&json),
        Err(json_error) => doc::decode(text).map_err(|_| Error::new(json_error.to_string())),
    }
}

fn finish(world: &mut World) -> Result<(), Error> {
    loop {
        world.run_until_idle()?;
        world.poll_io()?;
        if world.exit_code().is_some() {
            return Ok(());
        }
        let fired = world.fire_next_timer()?;
        world.poll_io()?;
        if world.exit_code().is_some() {
            return Ok(());
        }
        if world.outstanding() == 0 && !world.listening() && !fired {
            return Ok(());
        }
        if world.outstanding() > 0 || world.listening() {
            world.wait_io(std::time::Duration::from_millis(50))?;
        }
    }
}

fn artifact_path(source: &Path) -> PathBuf {
    let mut out = source.to_path_buf();
    let name = source
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("program.kith");
    if name.ends_with(".kith") {
        out.set_file_name(format!("{name}.ast"));
    } else {
        out.set_extension("kith.ast");
    }
    out
}
