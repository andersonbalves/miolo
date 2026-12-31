//! Test host only. Serve the compiled panel with the same router as the contract exporter.
use std::net::{Ipv4Addr, SocketAddrV4};
use std::path::PathBuf;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddrV4 = std::env::var("MIOLO_TEST_ADDRESS")?.parse()?;
    if *address.ip() != Ipv4Addr::LOCALHOST {
        return Err("Expected a loopback test address".into());
    }
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../front/dist");
    let listener = tokio::net::TcpListener::bind(address).await?;
    let (router, _) = miolo_server::router().split_for_parts();
    axum::serve(listener, router.fallback_service(ServeDir::new(assets))).await?;
    Ok(())
}
