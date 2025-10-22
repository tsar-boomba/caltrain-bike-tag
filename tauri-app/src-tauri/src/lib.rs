use tauri::{async_runtime, ipc::Channel};
use tauri_plugin_blec::models::{BleDevice, ScanFilter};
use uuid::uuid;

/// Custom command so we can pass a filter with our custom service ID to btleplug
#[tauri::command]
async fn scan(
    on_devices: Channel<Vec<BleDevice>>,
    timeout: u64,
) -> Result<(), tauri_plugin_blec::Error> {
    let handler = tauri_plugin_blec::get_handler().unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    async_runtime::spawn(async move {
        while let Some(devices) = rx.recv().await {
            on_devices
                .send(devices)
                .expect("failed to send device to the front-end");
        }
    });

    handler
        .discover(Some(tx), timeout, ScanFilter::Service(uuid!("B41C9628-F8C3-4F2B-8005-4AC70A4A06BB")), false)
        .await?;

    Ok(())
}

#[tauri::command]
async fn connected_device() -> Option<BleDevice> {
    let handler: &'static tauri_plugin_blec::Handler = tauri_plugin_blec::get_handler().unwrap();
    handler.connected_device().await.ok()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_blec::init())
        .invoke_handler(tauri::generate_handler![scan, connected_device])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
