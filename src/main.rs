use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

const WORKSPACE_FILE: &str = "workspace.toml";
const WORKSPACE_TEMPLATE: &str = include_str!("../templates/workspace.toml");

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let command = env::args().nth(1).unwrap_or_else(|| "help".to_string());

    match command.as_str() {
        "init" => init_workspace()?,
        "check" => check_workspace()?,
        "plan" => plan_workspace()?,
        "inventory" => inventory_environment(),
        "help" | "--help" | "-h" => print_help(),
        unknown => {
            eprintln!("unknown command: {unknown}");
            print_help();
            std::process::exit(2);
        }
    }

    Ok(())
}

fn init_workspace() -> io::Result<()> {
    if Path::new(WORKSPACE_FILE).exists() {
        println!("{WORKSPACE_FILE} already exists; leaving it unchanged.");
        return Ok(());
    }

    fs::write(WORKSPACE_FILE, WORKSPACE_TEMPLATE)?;
    println!("created {WORKSPACE_FILE}");
    Ok(())
}

fn check_workspace() -> io::Result<()> {
    let config = fs::read_to_string(WORKSPACE_FILE)?;

    let required_sections = [
        "[workspace]",
        "[tools]",
        "[npm.global]",
        "[data.safe]",
        "[data.rebuildable]",
        "[data.sensitive]",
        "[services.systemd]",
    ];
    let mut missing = Vec::new();

    for section in required_sections {
        if !config.contains(section) {
            missing.push(section);
        }
    }

    if missing.is_empty() {
        println!("ok: {WORKSPACE_FILE} has the expected demo sections");
    } else {
        println!("warning: {WORKSPACE_FILE} is missing sections:");
        for section in missing {
            println!("  - {section}");
        }
    }

    Ok(())
}

fn plan_workspace() -> io::Result<()> {
    let _config = fs::read_to_string(WORKSPACE_FILE)?;

    println!("demo plan:");
    println!("  1. read {WORKSPACE_FILE}");
    println!("  2. enter flake dev shell with: nix develop");
    println!("  3. install declared global npm CLIs from package/version list");
    println!("  4. migrate safe data paths only");
    println!("  5. clone rebuildable project repositories from URL list");
    println!("  6. review systemd services before enabling them in the target environment");
    println!("  7. skip sensitive paths unless an explicit encrypted secret flow exists");
    println!();
    println!("note: this first version is dry-run only; it does not copy, install, enable, or delete anything.");

    Ok(())
}

fn inventory_environment() {
    println!("devspace inventory \u{2014} read-only discovery");
    println!();

    print_command("system", "uname", &["-m"]);
    print_command("system", "uname", &["-s"]);

    println!("\n[tools]");
    for tool in [
        "git",
        "vim",
        "rustc",
        "cargo",
        "nix",
        "node",
        "npm",
        "cloudflared",
    ] {
        print_tool_path(tool);
    }

    println!("\n[npm.global]");
    print_command("npm", "npm", &["-g", "list", "--depth=0"]);

    println!("\n[systemd.user.services]");
    print_command(
        "systemd-user",
        "systemctl",
        &["--user", "list-unit-files", "--type=service", "--no-pager"],
    );

    println!("\n[systemd.system.services]");
    print_command(
        "systemd-system",
        "systemctl",
        &["list-unit-files", "--type=service", "--no-pager"],
    );

    println!("\n[data.candidates]");
    for path in [
        "~/.vimrc",
        "~/.vim",
        "~/.config",
        "~/.npmrc",
        "~/.ssh",
        "~/.gnupg",
        "~/.cache",
    ] {
        println!("  - {path}");
    }

    println!("\nnext: copy interesting lines into workspace.toml, then run `devspace plan`.");
}

fn print_tool_path(tool: &str) {
    match Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {tool}"))
        .output()
    {
        Ok(output) if output.status.success() => {
            print!("  {tool}: ");
            print_trimmed(&output.stdout);
        }
        _ => println!("  {tool}: not found"),
    }
}

fn print_command(label: &str, program: &str, args: &[&str]) {
    match Command::new(program).args(args).output() {
        Ok(output) => {
            if output.status.success() {
                print_trimmed(&output.stdout);
            } else {
                println!("  {label}: command failed or unavailable");
                print_trimmed(&output.stderr);
            }
        }
        Err(err) => println!("  {label}: could not run `{program}`: {err}"),
    }
}

fn print_trimmed(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        println!("  <empty>");
    } else {
        for line in trimmed.lines() {
            println!("  {line}");
        }
    }
}

fn print_help() {
    println!("devspace demo");
    println!();
    println!("usage:");
    println!("  devspace init       create workspace.toml from template");
    println!("  devspace check      check required config sections");
    println!("  devspace plan       print a dry-run migration/rebuild plan");
    println!("  devspace inventory  inspect current environment without changing it");
}
