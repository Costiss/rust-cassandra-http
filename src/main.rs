mod container;
mod database;
mod handlers;
mod models;
mod routes;
mod services;

use routes::api::create_routes;

use crate::container::AppContainer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let container = AppContainer::new().await?;

    let app = create_routes(container);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://0.0.0.0:3000");

    axum::serve(listener, app).await?;
    Ok(())
}
