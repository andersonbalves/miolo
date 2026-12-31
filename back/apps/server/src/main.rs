//! Local installation entry point. Resolves configuration and checks storage before listening.
use miolo_application::runtime::flows::local_configuration::start;
use std::{path::PathBuf, process::ExitCode};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(diagnostic) => {
            eprintln!("{diagnostic}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), String> {
    let (vars, cwd) = miolo_server::process_inputs()?;
    let configuration = start(&vars, &cwd).map_err(|error| error.diagnostic())?;
    for line in configuration.summary() {
        println!(
            "{} = {} (source: {})",
            line.field,
            line.value,
            line.source.label()
        );
    }
    let listener = tokio::net::TcpListener::bind(configuration.server_address.value)
        .await
        .map_err(|_| "startup_failed reason=bind field=server.address".to_string())?;
    let address = listener
        .local_addr()
        .map_err(|_| "startup_failed reason=local_address".to_string())?;
    println!("miolo: listening on {address}");
    let (router, _) = miolo_server::router().split_for_parts();
    axum::serve(
        listener,
        router.fallback_service(ServeDir::new(panel_directory()?)),
    )
    .await
    .map_err(|error| format!("startup_failed reason=serve detail={error}"))
}

/// The compiled panel ships in a `panel` folder beside the binary, so the install folder is the whole product.
fn panel_directory() -> Result<PathBuf, String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("startup_failed reason=executable detail={error}"))?;
    let folder = executable
        .parent()
        .ok_or_else(|| "startup_failed reason=executable_folder".to_string())?;
    Ok(folder.join("panel"))
}
