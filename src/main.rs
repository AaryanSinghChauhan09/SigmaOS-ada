#![forbid(unsafe_code)]
//! sigmaos-ada — Ada compilation-unit manager CLI.
//!
//! Usage:
//!   sigmaos-ada [--store <file>] info
//!   sigmaos-ada [--store <file>] unit add <name> <type> [source-file|-]
//!   sigmaos-ada [--store <file>] unit list | unit get <name> |
//!              unit remove <name> | unit compile <name> | unit compile-all
//!   sigmaos-ada [--store <file>] package add <name> [spec-file] [body-file] |
//!              package list | package get <name>
//!   sigmaos-ada [--store <file>] option add|remove|list ...
//!   sigmaos-ada [--store <file>] include add|list <path>
//!   sigmaos-ada [--store <file>] libpath add|list <path>
//!   sigmaos-ada [--store <file>] stats
//!
//! Store: --store > $SIGMAOS_ADA_STORE > XDG state sigmaos-ada/ada.json.
//! Unit types: spec, body, proc, func, gspec, gsub.

use ada::{AdaCompiler, AdaPackage, CompilationUnit, UnitType};
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_ADA_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("sigmaos-ada").join("ada.json")
}

fn strip_store(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--store" {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-ada: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-ada [--store f] info|unit|package|option|include|libpath|stats");
    std::process::exit(2);
}

fn read_source(arg: Option<&String>) -> Result<String, String> {
    match arg.map(String::as_str) {
        None | Some("-") => {
            let mut s = String::new();
            std::io::stdin()
                .lock()
                .read_to_string(&mut s)
                .map_err(|e| e.to_string())?;
            Ok(s)
        }
        Some(path) => std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}")),
    }
}

fn unit_type(s: &str) -> Option<UnitType> {
    Some(match s {
        "spec" => UnitType::PackageSpec,
        "body" => UnitType::PackageBody,
        "proc" => UnitType::Procedure,
        "func" => UnitType::Function,
        "gspec" => UnitType::GenericPackage,
        "gsub" => UnitType::GenericSubprogram,
        _ => return None,
    })
}

fn save(c: &AdaCompiler, path: &std::path::Path) -> Result<(), String> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    c.save_to(path).map_err(|e| format!("save: {e}"))
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let path = store_path(&raw);
    let args = strip_store(&raw);
    let Some(cmd) = args.first() else { usage() };

    let mut c = AdaCompiler::new();
    if let Err(e) = c.load_from(&path) {
        return fail(format!("load {}: {e}", path.display()));
    }

    let rest = &args[1..];
    let mut dirty = true;
    let result: Result<(), String> = match cmd.as_str() {
        "info" => {
            println!("name: {}", c.name);
            println!("version: {}", c.version);
            println!("path: {}", c.path);
            println!("options: {}", c.options.join(" "));
            println!("include_paths: {}", c.include_paths.join(":"));
            println!("library_paths: {}", c.library_paths.join(":"));
            dirty = false;
            Ok(())
        }
        "unit" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(name), Some(ty)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let Some(ut) = unit_type(ty) else {
                    return fail("unit type must be spec|body|proc|func|gspec|gsub");
                };
                let source = match read_source(rest.get(3)) {
                    Ok(s) => s,
                    Err(e) => return fail(e),
                };
                let unit = CompilationUnit {
                    name: name.clone(),
                    unit_type: ut,
                    source,
                    dependencies: vec![],
                    status: ada::CompilationStatus::NotCompiled,
                    object_file: None,
                    errors: vec![],
                    warnings: vec![],
                };
                c.add_compilation_unit(unit);
                println!("{name}");
                Ok(())
            }
            Some("list") => {
                for u in c.get_all_compilation_units() {
                    println!("{}\t{:?}\t{:?}", u.name, u.unit_type, u.status);
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(name) = rest.get(1) else { usage() };
                match c.get_compilation_unit(name) {
                    Some(u) => {
                        println!("name: {}", u.name);
                        println!("type: {:?}", u.unit_type);
                        println!("status: {:?}", u.status);
                        println!("object_file: {:?}", u.object_file);
                        println!("--- source ---\n{}", u.source);
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("unit '{name}' not found")),
                }
            }
            Some("remove") => {
                let Some(name) = rest.get(1) else { usage() };
                if c.remove_compilation_unit(name) {
                    Ok(())
                } else {
                    Err(format!("unit '{name}' not found"))
                }
            }
            Some("compile") => {
                let Some(name) = rest.get(1) else { usage() };
                if c.compile_unit(name) {
                    println!("{name}: ok");
                    Ok(())
                } else {
                    Err(format!("{name}: compilation failed"))
                }
            }
            Some("compile-all") => {
                let n = c.compile_all();
                println!("compiled {n} unit(s)");
                Ok(())
            }
            _ => usage(),
        },
        "package" => match rest.first().map(String::as_str) {
            Some("add") => {
                let Some(name) = rest.get(1) else { usage() };
                let spec = match read_source(rest.get(2)) {
                    Ok(s) => s,
                    Err(e) => return fail(e),
                };
                let body = match read_source(rest.get(3)) {
                    Ok(s) => s,
                    Err(e) => return fail(e),
                };
                let pkg = AdaPackage {
                    name: name.clone(),
                    spec,
                    body,
                    dependencies: vec![],
                    compiled: false,
                    object_file: None,
                    library_file: None,
                };
                c.add_package(pkg);
                println!("{name}");
                Ok(())
            }
            Some("list") => {
                for p in c.get_all_packages() {
                    println!("{}\tcompiled={}", p.name, p.compiled);
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(name) = rest.get(1) else { usage() };
                match c.get_package(name) {
                    Some(p) => {
                        println!("name: {}", p.name);
                        println!("compiled: {}", p.compiled);
                        println!("object_file: {:?}", p.object_file);
                        println!("--- spec ---\n{}", p.spec);
                        println!("--- body ---\n{}", p.body);
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("package '{name}' not found")),
                }
            }
            _ => usage(),
        },
        "option" => match (rest.first().map(String::as_str), rest.get(1)) {
            (Some("add"), Some(opt)) => {
                c.set_option(opt.clone());
                Ok(())
            }
            (Some("remove"), Some(opt)) => {
                if c.remove_option(opt) {
                    Ok(())
                } else {
                    Err(format!("option '{opt}' not found"))
                }
            }
            (Some("list"), _) => {
                for o in &c.options {
                    println!("{o}");
                }
                dirty = false;
                Ok(())
            }
            _ => usage(),
        },
        "include" | "libpath" => {
            let is_include = cmd == "include";
            match (rest.first().map(String::as_str), rest.get(1)) {
                (Some("add"), Some(p)) => {
                    if is_include {
                        c.add_include_path(p.clone());
                    } else {
                        c.add_library_path(p.clone());
                    }
                    Ok(())
                }
                (Some("list"), _) => {
                    let v = if is_include {
                        &c.include_paths
                    } else {
                        &c.library_paths
                    };
                    for p in v {
                        println!("{p}");
                    }
                    dirty = false;
                    Ok(())
                }
                _ => usage(),
            }
        }
        "stats" => {
            let s = c.get_statistics();
            println!("total_compilations: {}", s.total_compilations);
            println!("successful: {}", s.successful_compilations);
            println!("failed: {}", s.failed_compilations);
            println!("success_rate: {:.2}", s.success_rate);
            println!("total_units: {}", s.total_units);
            println!("compiled_units: {}", s.compiled_units);
            println!("total_packages: {}", s.total_packages);
            dirty = false;
            Ok(())
        }
        _ => usage(),
    };

    match result {
        Ok(()) => {
            if dirty {
                if let Err(e) = save(&c, &path) {
                    return fail(e);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}
