use axum::{
    Router,
    routing::{get,post}
};
use crate::handlers;
use handlers::{ConfigHandler,ConfigHandlerPtr};



#[derive(Clone)]
pub struct ConfigRouter {
    pub handler:ConfigHandlerPtr
}

impl ConfigRouter {
    pub fn new(handler:ConfigHandlerPtr) -> Self {
        Self {
            handler
        }
    }

    pub fn add_handlers(&self) -> Router {
        Router::new()
        .route("/", get(ConfigHandler::upload_page))
        .route("/url", post(ConfigHandler::create_url))
        .route("/urls/{name}", get(ConfigHandler::get_url))
        .with_state(self.handler.clone().unwrap().clone().borrow().clone())
    }
}

