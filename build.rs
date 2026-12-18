use std::{env, fs, path::PathBuf};

// Keep shared commands in desktop. Replace Tauri bindings only in the server build directory.
fn replace_once(source: &mut String, marker: &str, replacement: &str) {
    let (start, end) = source.split_once(marker).unwrap_or_else(|| {
        panic!("Изменился исходный код desktop. Не найден фрагмент {marker:?}")
    });
    assert!(end.contains(marker) == false, "Неоднозначный фрагмент {marker:?}");
    *source = format!("{start}{replacement}{end}");
}

fn commands(source: &str) -> String {
    source
        .replace("#[tauri::command]\n", "")
        .replace("tauri::State<State>", "&State")
        .replace("tauri::AppHandle", "Host")
        .replace("app.state::<State>()", "app")
        .replace("tauri::async_runtime::spawn_blocking", "tokio::task::spawn_blocking")
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Используем один каталог исходников для нативной сборки и Compose.
    println!("cargo:rerun-if-env-changed=BC_DESKTOP");
    println!("cargo:rerun-if-changed=.env");
    let desktop_dir = env::var("BC_DESKTOP").ok().or_else(|| {
        let config = fs::read_to_string(".env").ok()?;
        config.lines().find_map(|line| {
            let path = line.trim().strip_prefix("BC_DESKTOP=")?;
            Some(path.trim().trim_matches(['\'', '"']).to_owned())
        })
    });
    let root = match desktop_dir.as_deref() {
        None | Some("") => "../desktop",
        Some(path) => path,
    };
    let src = PathBuf::from(root)
        .join("src")
        .canonicalize()
        .expect("Укажите в BC_DESKTOP путь к BlankClean 1.6.2");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rustc-env=BC_DESKTOP_SRC={}", src.display());
    let read = |file: &str| {
        let path = src.join(file);
        fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("Не удалось прочитать {}: {e}", path.display()))
    };
    let desktop = read("main.rs");
    let (_, body) = desktop.split_once("use security_framework::passwords as keychain;")
        .expect("Не найдено начало контроллера desktop");
    let (body, _) = body.split_once("\nfn main() {").expect("Не найдена точка запуска Tauri");
    let mut controller = commands(body);
    replace_once(&mut controller, "use tauri::Manager;\n", "");
    replace_once(&mut controller, "    updates: updates::Updates,\n", "");
    replace_once(&mut controller, "gate: Mutex<privacy::Gate>", "gate: Arc<Mutex<privacy::Gate>>");
    replace_once(
        &mut controller,
        r#"#[cfg(target_os = "macos")]
                let missing = e.code() == -25300;
                #[cfg(not(target_os = "macos"))]
                let missing = matches!(e, keyring::Error::NoEntry);"#,
        "let missing = e.kind() == std::io::ErrorKind::NotFound;",
    );
    fs::write(out.join("controller.rs"), controller).unwrap();
    fs::write(out.join("vendor.rs"), commands(&read("vendor.rs"))).unwrap();
    let mut xiaomi = commands(&read("xiaomi.rs"));
    replace_once(&mut xiaomi, "    use tauri::Manager;\n", "");
    fs::write(out.join("xiaomi.rs"), xiaomi).unwrap();

    let privacy = read("privacy.rs");
    let (gate, _) = privacy.split_once("#[tauri::command]")
        .expect("Не найдена граница между общим режимом приватности и командами Tauri");
    fs::write(out.join("gate.rs"), gate).unwrap();

    // The server lacks the Swift Bonjour module on macOS, so use if_addrs there too.
    let lan = read("lan.rs")
        .replace("#[cfg(not(target_os = \"macos\"))]", "")
        .replace("#[cfg(target_os = \"macos\")]", "#[cfg(any())]");
    fs::write(out.join("lan.rs"), lan).unwrap();
}
