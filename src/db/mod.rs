use axum::http::StatusCode;
use mongodb:: {
    Client, Collection, Database, bson::{Document, doc}
};

use crate::models;
use models::Url;

#[derive(Clone)]
pub struct DB {
    pub uri: &'static str,
    pub database: Database

}

impl DB {
    pub fn new(uri:&'static str, database:Database) -> Self {
        Self {
            uri,
            database
        }
    }

    pub async fn init(uri:&'static str, database:&str) -> mongodb::error::Result<(Self)> {
        let client = Client::with_uri_str(uri).await?;
        client.database("admin").run_command(doc! { "ping": 1 }).await?;
        println!("Pinged your deployment. You successfully connected to MongoDB!");
        let database = client.database(database);
        database.create_collection("urls").await?;
        println!("Created collection urls");
        Ok((Self::new(uri, database)))
    }

    pub async fn create_url(&self,url:Url) -> mongodb::error::Result<()> {
        self.database.collection("urls").insert_one(url).await?;
        Ok(())
    }

    pub async fn get_content(&self, name:String) -> Result<String,StatusCode> {
        let filter = doc! {
            "name": name
        };
        match self.database.collection::<Document>("urls").find_one(filter).await {
            Ok(Some(doc)) => {
                match doc.get_str("content") {
                    Ok(content_str) => Ok(content_str.to_string()),
                    Err(_) => {
                        Err(StatusCode::NOT_FOUND)
                    }
                }
            },
            Ok(None) => {
                Err(StatusCode::NOT_FOUND)
            },
            Err(err) => {
                eprintln!("mongo db internal err: {:?}", err);
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}