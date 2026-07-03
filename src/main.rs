use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

const WORKSPACE_FILE: &str = "workspace.toml";
const WORKSPACE_TEMPLATE: &str = include_str!("../templates/workspace.toml");
const NPM_PREFIX: &str = "$HOME/.local/devspace/npm-global";

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const MAGENTA: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";

fn paint(color: &str, text: impl AsRef<str>) -> String {
    format!("{color}{}{RESET}", text.as_ref())
}

fn title(text: &str) -> String {
    paint(BOLD, text)
}

fn section(text: &str) -> String {
    paint(CYAN, text)
}

fn app_label(text: impl AsRef<str>) -> String {
    paint(MAGENTA, text)
}

fn command_text(text: impl AsRef<str>) -> String {
    paint(GREEN, text)
}

fn note_text(text: impl AsRef<str>) -> String {
    paint(YELLOW, text)
}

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
    services: Option<ServiceInfo>,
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
    repo: Option<String>,
    url: Option<String>,
    urls: Option<BTreeMap<String, String>>,
    target: Option<String>,
    build: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DirInfo {
    paths: Vec<String>,
    target: Option<String>,
    exclude: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct ServiceInfo {
    systemd: Option<Vec<String>>,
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
        "service-plan" => {
            let options = parse_remote_path_args(env::args().skip(2), "service-plan")?;
            service_plan(&options)?;
        }
        "import-npm-global" => import_npm_global()?,
        "rsync-plan" => {
            let options = parse_remote_path_args(env::args().skip(2), "rsync-plan")?;
            rsync_plan(&options)?;
        }
        "compare" => {
            let options = parse_remote_path_args(env::args().skip(2), "compare")?;
            compare_migration(&options)?;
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

    println!(
        "{} loaded workspace `{}`",
        paint(GREEN, "ok:"),
        workspace.name
    );
    println!("{}", section("apps:"));

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        println!(
            "  - {} ({}, {})",
            app.app.name,
            app.install.method,
            install_subject(&app)
        );
    }

    Ok(())
}

fn plan_workspace() -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;

    println!("{}", title("devspace demo plan"));
    println!("{} {}", section("workspace:"), workspace.name);
    println!();

    println!("{}", section("environment:"));
    println!("  - enter flake shell: nix develop");
    println!("  - npm global prefix: {NPM_PREFIX}");
    println!("  - add to PATH: export PATH=\"$HOME/.local/devspace/npm-global/bin:$PATH\"");
    println!();

    println!("{}", section("apps:"));
    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        print_app_plan(app_path, &app);
    }

    println!(
        "{}",
        note_text("note: dry-run only; this does not install, copy, enable, or delete anything.")
    );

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

    println!("{}", title("devspace install plan"));
    println!("{} {}", section("workspace:"), workspace.name);
    if let Ok(arch) = current_arch() {
        println!("{} {arch}", section("detected arch:"));
    }
    println!();
    println!("{}", section("commands:"));
    println!(
        "  {}",
        command_text("mkdir -p $HOME/.local/devspace/npm-global")
    );
    println!(
        "  {}",
        command_text("export PATH=\"$HOME/.local/devspace/npm-global/bin:$PATH\"")
    );

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        match install_command(&app) {
            Some(command) => {
                println!();
                println!(
                    "  # {} {}",
                    app_label(&app.app.name),
                    paint(DIM, format!("({app_path})"))
                );
                println!("  {}", command_text(command));
            }
            None => {
                println!();
                println!(
                    "  # {} {}",
                    app_label(&app.app.name),
                    paint(DIM, format!("({app_path})"))
                );
                println!("  # no install command for method `{}`", app.install.method);
            }
        }
    }

    println!();
    println!(
        "{}",
        note_text("note: dry-run only; copy commands manually after review.")
    );
    Ok(())
}

fn binary_url_for_current_arch(install: &InstallInfo) -> Option<String> {
    let arch = current_arch().ok()?;

    if let Some(urls) = &install.urls {
        if let Some(url) = urls.get(&arch) {
            return Some(url.clone());
        }
        if arch == "x86_64" {
            if let Some(url) = urls.get("amd64") {
                return Some(url.clone());
            }
        }
        if arch == "aarch64" {
            if let Some(url) = urls.get("arm64") {
                return Some(url.clone());
            }
        }
    }

    install.url.clone()
}

fn current_arch() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("uname").arg("-m").output()?;
    if !output.status.success() {
        return Err("failed to run uname -m".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn install_command(app: &AppProfile) -> Option<String> {
    match app.install.method.as_str() {
        "npm-global" => {
            let package = package_with_optional_version(
                app.install.package.as_str(),
                app.install.version.as_deref(),
            );
            Some(format!("npm install -g --prefix {NPM_PREFIX} {package}"))
        }
        "git" => {
            let repo = app.install.repo.as_ref()?;
            let target = app
                .install
                .target
                .as_deref()
                .unwrap_or("$HOME/.local/src/app");
            let build = app.install.build.as_deref();
            let clone_or_pull = format!(
                "if [ -d {target}/.git ]; then git -C {target} pull --ff-only; else git clone {repo} {target}; fi"
            );
            match build {
                Some(build) => Some(format!("{clone_or_pull} && cd {target} && {build}")),
                None => Some(clone_or_pull),
            }
        }
        "binary-url" => {
            let url = binary_url_for_current_arch(&app.install)?;
            let target = app.install.target.as_deref()?;
            Some(format!(
                "install -d $(dirname {target}) && curl -L {url} -o {target} && chmod +x {target}"
            ))
        }
        "system-package" | "none" => None,
        _ => None,
    }
}

fn install_subject(app: &AppProfile) -> String {
    match app.install.method.as_str() {
        "git" => app
            .install
            .repo
            .clone()
            .unwrap_or_else(|| app.install.package.clone()),
        "binary-url" => {
            binary_url_for_current_arch(&app.install).unwrap_or_else(|| app.install.package.clone())
        }
        _ => app.install.package.clone(),
    }
}

fn print_app_plan(path: &str, app: &AppProfile) {
    println!("  - {}", app_label(&app.app.name));
    println!("    config: {path}");

    match app.install.method.as_str() {
        "npm-global" => {
            let package = package_with_optional_version(
                app.install.package.as_str(),
                app.install.version.as_deref(),
            );
            println!("    install: npm install -g --prefix {NPM_PREFIX} {package}");
        }
        "git" => match install_command(app) {
            Some(command) => println!("    install: {command}"),
            None => println!("    install: git config incomplete"),
        },
        "binary-url" => match install_command(app) {
            Some(command) => println!("    install: {command}"),
            None => println!("    install: binary-url config incomplete"),
        },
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
    if let Some(services) = &app.services {
        if let Some(systemd) = &services.systemd {
            println!("    systemd services:");
            for service in systemd {
                println!("      - {service}");
            }
        }
    }
}

fn package_with_optional_version(package: &str, version: Option<&str>) -> String {
    match version {
        Some(version) if !version.trim().is_empty() => format!("{package}@{version}"),
        _ => package.to_string(),
    }
}

fn service_plan(options: &RemotePathOptions) -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;

    println!("{}", title("devspace service plan"));
    println!("{} {}", section("workspace:"), workspace.name);
    println!("{} {}", section("target base:"), options.target_base);
    if let Some(port) = options.ssh_port {
        println!("{} {port}", section("ssh port:"));
    }
    println!();
    println!("{}", section("commands:"));

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        let Some(services) = &app.services else {
            continue;
        };
        let Some(systemd) = &services.systemd else {
            continue;
        };
        if systemd.is_empty() {
            continue;
        }

        println!(
            "  # {} {}",
            app_label(&app.app.name),
            paint(DIM, format!("({app_path})"))
        );

        for service in systemd {
            let source = format!("/etc/systemd/system/{service}");
            let remote = parse_remote_base(&options.target_base)?;
            let target = format!("{}:{source}", remote.ssh_target);
            println!("  # review source unit first: systemctl cat {service}");
            println!(
                "  {}",
                command_text(rsync_command(&source, &target, options.ssh_port, &[]))
            );
        }
        println!("  # on target after review:");
        println!("  {}", command_text("systemctl daemon-reload"));
        for service in systemd {
            println!("  {}", command_text(format!("systemctl enable {service}")));
        }
        for service in systemd {
            println!("  {}", command_text(format!("systemctl restart {service}")));
        }
        println!();
    }

    println!(
        "{}",
        note_text("note: service-plan is dry-run/review only. Unit files may contain secrets in Environment= lines.")
    );
    Ok(())
}

struct RemotePathOptions {
    target_base: String,
    ssh_port: Option<u16>,
}

#[derive(Debug, Deserialize)]
struct ConnectionConfig {
    user: String,
    host: String,
    port: Option<u16>,
    base: String,
}

fn parse_remote_path_args(
    args: impl Iterator<Item = String>,
    command_name: &str,
) -> Result<RemotePathOptions, Box<dyn std::error::Error>> {
    let mut ssh_port = None;
    let mut target_base = None;
    let mut connection_name = None;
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
            "--connection" | "-c" => {
                connection_name = Some(args.next().ok_or("missing value after --connection")?);
            }
            "--help" | "-h" => {
                return Err(format!(
                    "usage: devspace {command_name} [--connection NAME | --ssh-port PORT user@host:/target/base]"
                )
                .into());
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown {command_name} option: {value}").into());
            }
            value => {
                if target_base.is_some() {
                    return Err(format!("{command_name} accepts only one target base").into());
                }
                target_base = Some(value.to_string());
            }
        }
    }

    if let Some(name) = connection_name {
        let connection = load_connection(&name)?;
        return Ok(RemotePathOptions {
            target_base: format!(
                "{}@{}:{}",
                connection.user, connection.host, connection.base
            ),
            ssh_port: ssh_port.or(connection.port),
        });
    }

    Ok(RemotePathOptions {
        target_base: target_base.ok_or_else(|| {
            format!("usage: devspace {command_name} [--connection NAME | --ssh-port PORT user@host:/target/base]")
        })?,
        ssh_port,
    })
}

fn load_connection(name: &str) -> Result<ConnectionConfig, Box<dyn std::error::Error>> {
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("connection name may only contain letters, numbers, '-' and '_'".into());
    }

    let path = format!("connections/{name}.toml");
    let config = fs::read_to_string(&path)?;
    let connection = toml::from_str(&config)?;
    Ok(connection)
}

fn rsync_plan(options: &RemotePathOptions) -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;

    println!("{}", title("devspace rsync plan"));
    println!("{} {}", section("workspace:"), workspace.name);
    println!("{} {}", section("target base:"), options.target_base);
    if let Some(port) = options.ssh_port {
        println!("{} {port}", section("ssh port:"));
    }
    println!();
    println!("{}", section("commands:"));

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        println!(
            "  # {} {}",
            app_label(&app.app.name),
            paint(DIM, format!("({app_path})"))
        );
        for source in &app.dirs.paths {
            let source_for_rsync = rsync_source(source);
            let target = rsync_target(
                &options.target_base,
                source,
                app.dirs.target.as_deref(),
                local_path_is_dir(source),
            );
            println!(
                "  {}",
                command_text(rsync_command(
                    &source_for_rsync,
                    &target,
                    options.ssh_port,
                    app.dirs.exclude.as_deref().unwrap_or(&[])
                ))
            );
        }
        println!();
    }

    println!(
        "{}",
        note_text(
            "note: generated commands use --dry-run. Remove --dry-run only after reviewing paths."
        )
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

fn rsync_source(source: &str) -> String {
    if local_path_is_dir(source) {
        ensure_trailing_slash(source)
    } else {
        source.to_string()
    }
}

fn rsync_target(
    target_base: &str,
    source: &str,
    target_override: Option<&str>,
    source_is_dir: bool,
) -> String {
    let target = match target_override {
        Some(target) => format!(
            "{}/{}",
            target_base.trim_end_matches('/'),
            target.trim_start_matches('/')
        ),
        None if source.starts_with('/') => match target_base.split_once(':') {
            Some((ssh_target, _)) => format!("{ssh_target}:{source}"),
            None => source.to_string(),
        },
        None => {
            let relative = source
                .strip_prefix("~/")
                .or_else(|| source.strip_prefix("$HOME/"))
                .unwrap_or(source);
            format!("{}/{}", target_base.trim_end_matches('/'), relative)
        }
    };

    if source_is_dir {
        ensure_trailing_slash(&target)
    } else {
        target
    }
}

fn ensure_trailing_slash(path: &str) -> String {
    if path.ends_with('/') {
        path.to_string()
    } else {
        format!("{path}/")
    }
}

fn local_path_is_dir(path: &str) -> bool {
    Path::new(&expand_home(path)).is_dir()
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

fn compare_migration(options: &RemotePathOptions) -> Result<(), Box<dyn std::error::Error>> {
    let workspace = load_workspace()?;
    let remote = parse_remote_base(&options.target_base)?;
    let mut compare_apps = Vec::new();
    let mut remote_paths = Vec::new();

    for app_path in &workspace.apps {
        let app = load_app_profile(app_path)?;
        let mut paths = Vec::new();

        for source in &app.dirs.paths {
            let local_exists = local_path_exists(source);
            let target = rsync_target(
                &options.target_base,
                source,
                app.dirs.target.as_deref(),
                local_path_is_dir(source),
            );
            let remote_path = remote_path_from_rsync_target(&target)?;
            remote_paths.push(remote_path.clone());
            paths.push(ComparePath {
                source: source.clone(),
                remote_path,
                local_exists,
            });
        }

        compare_apps.push(CompareApp {
            app_path: app_path.clone(),
            app_name: app.app.name,
            paths,
        });
    }

    let remote_exists = remote_paths_exist(&remote.ssh_target, &remote_paths, options.ssh_port)?;

    println!("{}", title("devspace migration compare"));
    println!("{} {}", section("workspace:"), workspace.name);
    println!("{} {}", section("target base:"), options.target_base);
    if let Some(port) = options.ssh_port {
        println!("{} {port}", section("ssh port:"));
    }
    println!();
    println!("{}", section("status:"));

    for app in compare_apps {
        println!(
            "  # {} {}",
            app_label(&app.app_name),
            paint(DIM, format!("({})", app.app_path))
        );

        for path in app.paths {
            let remote_exists = *remote_exists.get(&path.remote_path).unwrap_or(&false);
            let status = migration_status(path.local_exists, remote_exists);

            println!(
                "    {} local={} remote={} {}",
                status_label(status),
                bool_label(path.local_exists),
                bool_label(remote_exists),
                paint(DIM, &path.source)
            );
            println!("      remote: {}", paint(DIM, path.remote_path));
        }
        println!();
    }

    println!(
        "{}",
        note_text(
            "note: compare checks existence only; it does not prove file contents are identical."
        )
    );
    Ok(())
}

struct CompareApp {
    app_path: String,
    app_name: String,
    paths: Vec<ComparePath>,
}

struct ComparePath {
    source: String,
    remote_path: String,
    local_exists: bool,
}

struct RemoteBase {
    ssh_target: String,
}

fn parse_remote_base(target_base: &str) -> Result<RemoteBase, Box<dyn std::error::Error>> {
    let (ssh_target, _) = target_base
        .split_once(':')
        .ok_or("target must look like user@host:/base/path")?;

    Ok(RemoteBase {
        ssh_target: ssh_target.to_string(),
    })
}

fn remote_path_from_rsync_target(target: &str) -> Result<String, Box<dyn std::error::Error>> {
    let (_, path) = target
        .split_once(':')
        .ok_or("target must look like user@host:/base/path")?;
    Ok(path.to_string())
}

fn local_path_exists(path: &str) -> bool {
    Path::new(&expand_home(path)).exists()
}

fn expand_home(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        match local_home_dir() {
            Some(home) => format!("{home}/{rest}"),
            None => path.to_string(),
        }
    } else if let Some(rest) = path.strip_prefix("$HOME/") {
        match local_home_dir() {
            Some(home) => format!("{home}/{rest}"),
            None => path.to_string(),
        }
    } else {
        path.to_string()
    }
}

fn local_home_dir() -> Option<String> {
    if let Ok(home) = env::var("HOME") {
        if !home.trim().is_empty() {
            return Some(home);
        }
    }

    let output = Command::new("sh")
        .arg("-c")
        .arg("getent passwd \"$(id -un)\" | cut -d: -f6")
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let home = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if home.is_empty() {
        None
    } else {
        Some(home)
    }
}

fn remote_paths_exist(
    ssh_target: &str,
    remote_paths: &[String],
    ssh_port: Option<u16>,
) -> Result<HashMap<String, bool>, Box<dyn std::error::Error>> {
    if remote_paths.is_empty() {
        return Ok(HashMap::new());
    }

    let quoted_paths = remote_paths
        .iter()
        .map(|path| shell_quote(path))
        .collect::<Vec<_>>()
        .join(" ");
    let script = format!(
        "for p in {quoted_paths}; do if test -e \"$p\"; then printf '%s\\t1\\n' \"$p\"; else printf '%s\\t0\\n' \"$p\"; fi; done"
    );

    let mut command = Command::new("ssh");
    if let Some(port) = ssh_port {
        command.args(["-p", &port.to_string()]);
    }
    let output = command.arg(ssh_target).arg(script).output()?;

    if !output.status.success() {
        return Err(format!(
            "remote compare failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    let mut results = HashMap::new();
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some((path, exists)) = line.split_once('\t') {
            results.insert(path.to_string(), exists == "1");
        }
    }

    Ok(results)
}

#[derive(Clone, Copy)]
enum MigrationStatus {
    Migrated,
    MissingRemote,
    MissingLocal,
    RemoteOnly,
}

fn migration_status(local_exists: bool, remote_exists: bool) -> MigrationStatus {
    match (local_exists, remote_exists) {
        (true, true) => MigrationStatus::Migrated,
        (true, false) => MigrationStatus::MissingRemote,
        (false, true) => MigrationStatus::RemoteOnly,
        (false, false) => MigrationStatus::MissingLocal,
    }
}

fn status_label(status: MigrationStatus) -> String {
    match status {
        MigrationStatus::Migrated => paint(GREEN, "migrated"),
        MigrationStatus::MissingRemote => paint(YELLOW, "missing-remote"),
        MigrationStatus::MissingLocal => paint(DIM, "missing-local"),
        MigrationStatus::RemoteOnly => paint(YELLOW, "remote-only"),
    }
}

fn bool_label(value: bool) -> String {
    if value {
        paint(GREEN, "yes")
    } else {
        paint(DIM, "no")
    }
}

#[derive(Debug)]
struct NpmPackage {
    package: String,
    version: String,
}

fn import_npm_global() -> Result<(), Box<dyn std::error::Error>> {
    let packages = list_npm_global_packages()?;

    if packages.is_empty() {
        println!("no global npm packages found");
        return Ok(());
    }

    fs::create_dir_all("apps")?;

    let mut created = Vec::new();
    let mut skipped = Vec::new();

    for package in packages {
        let app_name = app_name_from_package(&package.package);
        let app_path = format!("apps/{app_name}.toml");

        if Path::new(&app_path).exists() {
            skipped.push(app_path);
            continue;
        }

        fs::write(&app_path, npm_app_toml(&app_name, &package))?;
        add_app_to_workspace(&app_path)?;
        created.push(app_path);
    }

    println!("{}", title("npm global import result"));
    for path in created {
        println!("  {} {path}", paint(GREEN, "created:"));
    }
    for path in skipped {
        println!("  {} {path}", paint(YELLOW, "skipped existing:"));
    }
    println!();
    println!(
        "{}",
        note_text("next: review generated apps/*.toml, especially [dirs].paths before rsync.")
    );

    Ok(())
}

fn list_npm_global_packages() -> Result<Vec<NpmPackage>, Box<dyn std::error::Error>> {
    let output = Command::new("npm")
        .args(["-g", "list", "--depth=0", "--json"])
        .output()?;

    if !output.status.success() {
        return Err(format!(
            "npm global list failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    let root: Value = serde_json::from_slice(&output.stdout)?;
    let mut packages = Vec::new();

    if let Some(dependencies) = root.get("dependencies").and_then(|value| value.as_object()) {
        let sorted: BTreeMap<_, _> = dependencies.iter().collect();
        for (name, meta) in sorted {
            let version = meta
                .get("version")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string();

            if !version.is_empty() {
                packages.push(NpmPackage {
                    package: name.to_string(),
                    version,
                });
            }
        }
    }

    Ok(packages)
}

fn npm_app_toml(app_name: &str, package: &NpmPackage) -> String {
    let dirs = guess_dirs_for_app(app_name, &package.package);
    let dirs_toml = dirs
        .iter()
        .map(|path| format!("  {path:?},"))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r#"# Generated by `devspace import-npm-global`.
# Review dirs before migrating; AI CLI directories may contain auth state.

[app]
name = {app_name:?}

[install]
method = "npm-global"
package = {package_name:?}
version = {version:?}

[dirs]
paths = [
{dirs_toml}
]
"#,
        app_name = app_name,
        package_name = package.package,
        version = package.version,
        dirs_toml = dirs_toml
    )
}

fn guess_dirs_for_app(app_name: &str, package_name: &str) -> Vec<String> {
    match package_name {
        "@openai/codex" => vec!["~/.codex".to_string()],
        "opencode-ai" => vec!["~/.config/opencode".to_string()],
        "@twsxtd/hapi" => vec!["~/.hapi".to_string(), "~/.config/hapi".to_string()],
        "@anthropic-ai/claude-code" => vec!["~/.claude".to_string()],
        "@google/gemini-cli" => vec!["~/.gemini".to_string()],
        _ => vec![format!("~/.config/{app_name}")],
    }
}

fn app_name_from_package(package_name: &str) -> String {
    let raw_name = match package_name {
        "@openai/codex" => "codex".to_string(),
        "@anthropic-ai/claude-code" => "claude-code".to_string(),
        "@google/gemini-cli" => "gemini-cli".to_string(),
        "@twsxtd/hapi" => "hapi".to_string(),
        scoped if scoped.starts_with('@') => scoped.trim_start_matches('@').replace('/', "-"),
        other => other.to_string(),
    };

    raw_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

fn add_app_to_workspace(app_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut config = fs::read_to_string(WORKSPACE_FILE)?;
    let entry = format!("  {app_path:?},");

    if config.contains(&entry) || config.contains(&format!("{app_path:?}")) {
        return Ok(());
    }

    let apps_pos = config
        .find("apps = [")
        .ok_or("workspace.toml is missing `apps = [`")?;
    let rest = &config[apps_pos..];
    let close_offset = rest
        .find(']')
        .ok_or("workspace.toml apps array is missing closing `]`")?;
    let insert_pos = apps_pos + close_offset;

    config.insert_str(insert_pos, &format!("{entry}\n"));
    fs::write(WORKSPACE_FILE, config)?;
    Ok(())
}

fn inventory_environment() {
    println!("{}", title("devspace inventory — read-only discovery"));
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
    println!("{}", title("devspace demo"));
    println!();
    println!("{}", section("usage:"));
    println!("  devspace init       create workspace.toml from template");
    println!("  devspace check      validate workspace and app configs");
    println!("  devspace plan       print a dry-run migration/rebuild plan");
    println!("  devspace install-plan");
    println!("                      print install commands for app configs");
    println!("  devspace service-plan [--connection NAME | --ssh-port PORT user@host:/base]");
    println!("                      print systemd unit migration commands");
    println!("  devspace import-npm-global");
    println!("                      generate app configs from npm global packages");
    println!("  devspace rsync-plan [--connection NAME | --ssh-port PORT user@host:/base]");
    println!("                      print rsync --dry-run commands for app dirs");
    println!("  devspace compare [--connection NAME | --ssh-port PORT user@host:/base]");
    println!("                      compare local and remote app data path existence");
    println!("  devspace inventory  inspect current environment without changing it");
}
