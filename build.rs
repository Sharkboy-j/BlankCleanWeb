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
        .replace("app.state::<State>()", "app.as_ref()")
        .replace("tauri::async_runtime::spawn_blocking", "tokio::task::spawn_blocking")
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let desktop = include_str!("../desktop/src/main.rs");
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
    fs::write(out.join("vendor.rs"), commands(include_str!("../desktop/src/vendor.rs"))).unwrap();

    let (gate, _) = include_str!("../desktop/src/privacy.rs").split_once("#[tauri::command]")
        .expect("Не найдена граница между общим режимом приватности и командами Tauri");
    fs::write(out.join("gate.rs"), gate).unwrap();

    // The server lacks the Swift Bonjour module on macOS, so use if_addrs there too.
    let lan = include_str!("../desktop/src/lan.rs")
        .replace("#[cfg(not(target_os = \"macos\"))]", "")
        .replace("#[cfg(target_os = \"macos\")]", "#[cfg(any())]");
    fs::write(out.join("lan.rs"), lan).unwrap();
}
