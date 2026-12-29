slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    if let Err(error) = slint::android::init(app) {
        eprintln!("Initialisation Android impossible : {error}");
        return;
    }

    match MainWindow::new() {
        Ok(window) => {
            if let Err(error) = window.run() {
                eprintln!("Erreur de l'interface : {error}");
            }
        }
        Err(error) => eprintln!("Création de la fenêtre impossible : {error}"),
    }
}
