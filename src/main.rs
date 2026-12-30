use axum::Router;
use tokio::net::TcpListener;

mod config;
mod engine;
mod routes;

/*
 * TODO:
 * - SQLx to connect to the production database, with tables that only THIS project manages.
 * - Right now there is no game ID or anything of the sort set anywhere. That needs to be done,
 *      kinda overlooked that oops.
 * - API routes for all the events. Insert into db.
 * - API route for generating the votecount data, probably leave the formatting to the client.
 * - I forgot to like.. have the post number stored in the calculated VC as I do in fact use that
 *      in the one we currently use.
 */

fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    serve()
}

#[tokio::main]
async fn serve() -> std::io::Result<()> {
    let app = Router::new().merge(routes::router());
    let address = format!("0.0.0.0:{}", config::CONFIG.port);
    let listener = TcpListener::bind(address.clone()).await?;
    println!("Listening on {address}");
    axum::serve(listener, app).await
}
