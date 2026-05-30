#![allow(unused)]

use axum::serve;

use crate::handlers::ConfigHandler;
mod handlers;
mod models;
mod router;
mod db;


#[tokio::main]
async fn main() {
    let db = db::DB::init("mongodb://admin:password123@mongodb:27017/?authSource=admin","markups").await.unwrap();
    let handler = ConfigHandler::new(db);
    let router = router::ConfigRouter::new(handler).add_handlers();
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    serve(listener, router).await.unwrap()
}
