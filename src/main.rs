use serde::Deserialize;
use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

const WORKSPACE_FILE: &str = "workspace.toml";
const WORKSPACE_TEMPLATE: &str = include_str!("../templates/workspace.toml");
const NPM_PREFIX: &str = "$HOME/.local/devspace/npm-global";

#[derive(Debug, Deserialize)]
struct WorkspaceConfig {
    name: String,
    apps: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct AppProfile {
    app: AppInfo,
    install: InstallInfo,
    dirs: DirInfo,
}

#[derive(Debug, Deserialize)]
struct AppInfo {
    name: String,
}

#[derive(Debug, Deserialize)]
struct InstallInfo {
    method: String,
    package: String,
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DirInfo {
    paths: Vec<String>,
    target: Option<String>,
    exclude: Option<Vec<String>>,
}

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
        "install-plan" => install_plan()?,
        "rsync-plan" => {
            let options = parse_rsync_plan_args(env::args().skip(2))?;
            rsync_plan(&options)?;
        }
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

fn check_workspace() -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;

    println!("ok: loaded workspace `{}`", workspace.name);
    println!("apps:");

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        println!(
            "  - {} ({}, {})",
            app.app.name, app.install.method, app.install.package
        );
    }

    Ok(())
}

fn plan_workspace() -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;

    println!("devspace demo plan");
    println!("workspace: {}", workspace.name);
    println!();

    println!("environment:");
    println!("  - enter flake shell: nix develop");
    println!("  - npm global prefix: {NPM_PREFIX}");
    println!("  - add to PATH: export PATH=\"$HOME/.local/devspace/npm-global/bin:$PATH\"");
    println!();

    println!("apps:");
    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        print_app_plan(app_path, &app);
    }

    println!("note: dry-run only; this does not install, copy, enable, or delete anything.");

    Ok(())
}

fn load_workspace() -> Result<WorkspaceConfig, Box<dyn std::error::Error>> {
    let config = fs::read_to_string(WORKSPACE_FILE)?;
    let workspace = toml::from_str(&config)?;
    Ok(workspace)
}

fn load_app_profile(path: &str) -> Result<AppProfile, Box<dyn std::error::Error>> {
    let config = fs::read_to_string(path)?;
    let app = toml::from_str(&config)?;
    Ok(app)
}

fn install_plan() -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;

    println!("devspace install plan");
    println!("workspace: {}", workspace.name);
    println!();
    println!("commands:");
    println!("  mkdir -p $HOME/.local/devspace/npm-global");
    println!("  export PATH=\"$HOME/.local/devspace/npm-global/bin:$PATH\"");

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        match install_command(&app) {
            Some(command) => {
                println!();
                println!("  # {} ({app_path})", app.app.name);
                println!("  {command}");
            }
            None => {
                println!();
                println!("  # {} ({app_path})", app.app.name);
                println!("  # no install command for method `{}`", app.install.method);
            }
        }
    }

    println!();
    println!("note: dry-run only; copy commands manually after review.");
    Ok(())
}

fn install_command(app: &AppProfile) -> Option<String> {
    match app.install.method.as_str() {
        "npm-global" => {
            let package =
                package_with_optional_version(&app.install.package, app.install.version.as_deref());
            Some(format!("npm install -g --prefix {NPM_PREFIX} {package}"))
        }
        "system-package" | "none" => None,
        _ => None,
    }
}

fn print_app_plan(path: &str, app: &AppProfile) {
    println!("  - {}", app.app.name);
    println!("    config: {path}");

    match app.install.method.as_str() {
        "npm-global" => {
            let package =
                package_with_optional_version(&app.install.package, app.install.version.as_deref());
            println!("    install: npm install -g --prefix {NPM_PREFIX} {package}");
        }
        "system-package" => {
            println!(
                "    install: provide `{}` from flake/system package",
                app.install.package
            );
        }
        "none" => {
            println!("    install: none");
        }
        other => {
            println!(
                "    install: unsupported method `{other}` for `{}`",
                app.install.package
            );
        }
    }

    println!("    dirs to review:");
    for path in &app.dirs.paths {
        match &app.dirs.target {
            Some(target) => println!("      - {path} -> {target}"),
            None => println!("      - {path}"),
        }
    }
    if let Some(exclude) = &app.dirs.exclude {
        println!("    excludes:");
        for pattern in exclude {
            println!("      - {pattern}");
        }
    }
}

fn package_with_optional_version(package: &str, version: Option<&str>) -> String {
    match version {
        Some(version) if !version.trim().is_empty() => format!("{package}@{version}"),
        _ => package.to_string(),
    }
}

struct RsyncPlanOptions {
    target_base: String,
    ssh_port: Option<u16>,
}

fn parse_rsync_plan_args(
    args: impl Iterator<Item = String>,
) -> Result<RsyncPlanOptions, Box<dyn std::error::Error>> {
    let mut ssh_port = None;
    let mut target_base = None;
    let mut args = args.peekable();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ssh-port" => {
                let port = args
                    .next()
                    .ok_or("missing value after --ssh-port")?
                    .parse::<u16>()?;
                ssh_port = Some(port);
            }
            "--help" | "-h" => {
                return Err(
                    "usage: devspace rsync-plan [--ssh-port PORT] user@host:/target/base".into(),
                );
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown rsync-plan option: {value}").into());
            }
            value => {
                if target_base.is_some() {
                    return Err("rsync-plan accepts only one target base".into());
                }
                target_base = Some(value.to_string());
            }
        }
    }

    Ok(RsyncPlanOptions {
        target_base: target_base
            .ok_or("usage: devspace rsync-plan [--ssh-port PORT] user@host:/target/base")?,
        ssh_port,
    })
}

fn rsync_plan(options: &RsyncPlanOptions) -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;

    println!("devspace rsync plan");
    println!("workspace: {}", workspace.name);
    println!("target base: {}", options.target_base);
    if let Some(port) = options.ssh_port {
        println!("ssh port: {port}");
    }
    println!();
    println!("commands:");

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        println!("  # {} ({app_path})", app.app.name);
        for source in &app.dirs.paths {
            let target = rsync_target(&options.target_base, source, app.dirs.target.as_deref());
            println!(
                "  {}",
                rsync_command(
                    source,
                    &target,
                    options.ssh_port,
                    app.dirs.exclude.as_deref().unwrap_or(&[])
                )
            );
        }
        println!();
    }

    println!(
        "note: generated commands use --dry-run. Remove --dry-run only after reviewing paths."
    );
    Ok(())
}

fn rsync_command(source: &str, target: &str, ssh_port: Option<u16>, excludes: &[String]) -> String {
    let exclude_args = excludes
        .iter()
        .map(|pattern| format!(" --exclude {}", shell_quote(pattern)))
        .collect::<String>();

    match ssh_port {
        Some(port) => format!(
            "rsync -avh --dry-run{exclude_args} -e {} {} {}",
            shell_quote(&format!("ssh -p {port}")),
            shell_quote(source),
            shell_quote(target)
        ),
        None => format!(
            "rsync -avh --dry-run{exclude_args} {} {}",
            shell_quote(source),
            shell_quote(target)
        ),
    }
}

fn rsync_target(target_base: &str, source: &str, target_override: Option<&str>) -> String {
    let relative = match target_override {
        Some(target) => target.trim_start_matches('/'),
        None => source
            .strip_prefix("~/")
            .or_else(|| source.strip_prefix("$HOME/"))
            .or_else(|| source.strip_prefix('/'))
            .unwrap_or(source),
    };

    format!("{}/{}", target_base.trim_end_matches('/'), relative)
}

fn shell_quote(value: &str) -> String {
    if value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | ':' | '@' | '~'))
    {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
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

    println!(
        "\nnext: copy interesting lines into workspace.toml/apps/*.toml, then run `devspace plan`."
    );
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
    println!("  devspace check      validate workspace and app configs");
    println!("  devspace plan       print a dry-run migration/rebuild plan");
    println!("  devspace install-plan");
    println!("                      print install commands for app configs");
    println!("  devspace rsync-plan [--ssh-port PORT] user@host:/base");
    println!("                      print rsync --dry-run commands for app dirs");
    println!("  devspace inventory  inspect current environment without changing it");
}
