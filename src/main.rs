use axum::{Router, routing::get};
use tokio::net::TcpListener;

fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    serve()
}

#[tokio::main]
async fn serve() -> std::io::Result<()> {
    let app = Router::new().route("/", get(test_endpoint));
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    println!("Listening on 0.0.0.0:3000");
    axum::serve(listener, app).await
}

async fn test_endpoint() -> &'static str {
    "Wow"
}
