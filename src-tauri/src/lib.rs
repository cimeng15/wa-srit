use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

// Host yang diizinkan dirender di dalam webview. Selain ini (link eksternal)
// dibuka di browser default dan navigasi di dalam app diblokir.
const ALLOWED_HOSTS: &[&str] = &["web.whatsapp.com", "whatsapp.com", "www.whatsapp.com"];

fn is_external(url: &tauri::Url) -> bool {
    match url.host_str() {
        // scheme non-http (mis. about:blank, blob:, file:) biarkan webview
        None => false,
        Some(h) => !ALLOWED_HOSTS.contains(&h),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // Instance kedua dicoba dijalankan: cukup fokuskan yang sudah ada.
            // Menghemat RAM karena tidak pernah ada >1 proses app + webview.
            if let Some(win) = app.get_webview_window("main") {
                win.show().ok();
                win.set_focus().ok();
            }
        }))
        .on_navigation(|webview, url| {
            // Link eksternal (mis. wa.me, api.whatsapp.com, help links) ->
            // buka di browser default user, jangan dirender di sini.
            if is_external(&url) {
                use tauri_plugin_opener::OpenerExt;
                let _ = webview
                    .app_handle()
                    .opener()
                    .open_url(url.as_str(), None::<&str>);
                return false;
            }
            true
        })
        .on_window_event(|window, event| match event {
            // Hemat RAM & nyaman: tombol X hanya sembunyikan ke tray, app tetap
            // bisa menerima notifikasi; window tetap satu, tidak bertambah.
            WindowEvent::CloseRequested { api, .. } => {
                window.hide().ok();
                api.prevent_close();
            }
            _ => {}
        })
        .setup(|app| {
            let show = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;

            let _tray = TrayIconBuilder::with_id("main")
                .tooltip("Wa-Srit!")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            win.show().ok();
                            win.set_focus().ok();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(win) = tray.app_handle().get_webview_window("main") {
                            win.show().ok();
                            win.set_focus().ok();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
