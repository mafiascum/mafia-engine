use axum::Router;
use tokio::net::TcpListener;

mod config;
mod engine;
mod models;
mod routes;

/*
 * TODO:
 * - Right now there is no game ID or anything of the sort set anywhere. That needs to be done,
 *      kinda overlooked that oops.
 * - API routes for all the events. Insert into db.
 * - API route for generating the votecount data, probably leave the formatting to the client.
 * - I forgot to like.. have the post number stored in the calculated VC as I do in fact use that
 *      in the one we currently use.
 */

fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    serve()
}

#[tokio::main]
async fn serve() -> anyhow::Result<()> {
    let config = config::Config::load()?;
    let database = models::setup_database(&config.database_url).await?;
    let app = Router::new().merge(routes::router(database));
    let address = "0.0.0.0:3000";
    let listener = TcpListener::bind(address).await?;
    println!("Listening on {address}");
    axum::serve(listener, app).await?;
    Ok(())
}
