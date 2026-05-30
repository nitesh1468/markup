use core::error;
use std::rc::Rc;
use std::cell::RefCell;
use axum::{
    Json,
    http::{StatusCode, Uri, header::{self, HeaderMap}},
    response::Html,
    extract::{State, Path}
};

use serde_json::{{json, Value}};
use crate::db::DB;
use crate::models;
use models::Url;

pub type ConfigHandlerPtr = Option<Rc<RefCell<ConfigHandler>>>;

#[derive(Clone)]
pub struct ConfigHandler {
    db:DB
}

impl ConfigHandler {
    pub fn new(db:DB) -> ConfigHandlerPtr {
        Some(
            Rc::new(
                RefCell::new(
                    Self {
                        db
                    }
                )
            )
        )
    }

    pub async fn create_url(State(state):State<ConfigHandler>,content:String) -> Result<Json<Value>,StatusCode> {
        let name = nanoid::nanoid!();
        let url = Url::new(&name, &content);
        let mut msg:String = String::new();
        match state.db.create_url(url).await {
            Ok(_) => {
                msg = String::from("success");
            },
            Err(err) => {
                msg = format!("{err:?}");
            }
        }
        Ok((Json(json!(
            {
                "message" : msg,
                "id": name 
            }
        ))))
    }

    pub async fn upload_page() -> Html<&'static str> {
        Html(include_str!("../../static/upload.html"))
    }

    pub async fn get_url(State(state):State<ConfigHandler>,Path(name): Path<String>) -> Html<String> {
        match state.db.get_content(name).await {
            Ok(content) => {
                Html (
                    content
                )
            },
            Err(error) => {
                Html (
                    format!("{error:?}")
                )
            }
        }
        
    }
}