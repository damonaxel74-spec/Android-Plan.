
slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    if let Err(error) = slint::android::init(app.clone()) {
        eprintln!("Initialisation Android impossible : {error}");
        return;
    }

    match MainWindow::new() {
        Ok(window) => {
            let app_for_location = app.clone();
            let weak_window = window.as_weak();

            window.on_locate_requested(move || {
                let app = app_for_location.clone();
                let weak = weak_window.clone();

                app_for_location.run_on_java_main_thread(Box::new(move || {
                    let result = (|| -> Result<String, String> {
                        let vm = unsafe {
                            jni::JavaVM::from_raw(app.vm_as_ptr().cast())
                        };

                        vm.attach_current_thread(|env| {
                            let activity_ptr =
                                app.activity_as_ptr() as jni::sys::jobject;

                            let activity = unsafe {
                                jni::objects::JObject::from_raw(activity_ptr)
                            };

                            let value = env.call_static_method(
                                "com/androidplan/app/LocationBridge",
                                "getLocation",
                                "(Landroid/app/Activity;)Ljava/lang/String;",
                                &[jni::objects::JValue::Object(&activity)],
                            )?;

                            let object = value.l()?;
                            let location =
                                jni::objects::JString::from(object);

                            let text: String =
                                env.get_string(&location)?.into();

                            Ok(text)
                        })
                        .map_err(|error| error.to_string())?
                    })();

                    let message = match result {
                        Ok(value) if value == "PERMISSION_REQUIRED" =>
                            "Autorisation GPS demandée. Autorise la localisation, puis réessaie.".to_string(),
                        Ok(value) if value == "LOCATION_UNAVAILABLE" =>
                            "Position indisponible. Active le GPS et réessaie.".to_string(),
                        Ok(value) if value == "LOCATION_ERROR" =>
                            "Erreur lors de la récupération de la position.".to_string(),
                        Ok(value) => format!("Position GPS : {value}"),
                        Err(error) => format!("Erreur GPS : {error}"),
                    };

                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(window) = weak.upgrade() {
                            window.set_status_message(message.into());
                        }
                    });
                }));
            });

            if let Err(error) = window.run() {
                eprintln!("Erreur de l'interface : {error}");
            }
        }
        Err(error) => {
            eprintln!("Création de la fenêtre impossible : {error}");
        }
    }
}
