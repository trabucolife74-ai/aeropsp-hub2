use serde_json::{json, Value};
use tauri::{plugin::{Builder, TauriPlugin}, AppHandle, Wry};

#[cfg(target_os = "android")]
struct Handle(tauri::plugin::PluginHandle<Wry>);

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("emu").setup(|_app, _api| {
        #[cfg(target_os = "android")]
        {
            use tauri::Manager;
            _app.manage(Handle(_api.register_android_plugin("com.aeropsp.hub", "EmulatorPlugin")?));
        }
        Ok(())
    }).build()
}

fn run(_app: &AppHandle, _cmd: &str, _args: Value) -> Result<Value, String> {
    #[cfg(target_os = "android")]
    {
        use tauri::Manager;
        return _app.state::<Handle>().0.run_mobile_plugin(_cmd, _args).map_err(|e| e.to_string());
    }
    #[allow(unreachable_code)]
    Err("Disponível apenas no Android".into())
}

#[tauri::command]
pub async fn android_pick(app: AppHandle) -> Result<Value, String> { run(&app, "pick", json!({})) }
#[tauri::command]
pub async fn android_open(app: AppHandle, uri: String) -> Result<Value, String> { run(&app, "open", json!({ "uri": uri })) }
