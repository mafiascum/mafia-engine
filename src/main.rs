use axum::Router;
use tokio::net::TcpListener;

mod engine;
mod routes;

fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    serve()
}

#[tokio::main]
async fn serve() -> std::io::Result<()> {
    let app = Router::new().merge(routes::router());
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    println!("Listening on 0.0.0.0:3000");
    axum::serve(listener, app).await
}
