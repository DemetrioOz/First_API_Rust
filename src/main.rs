use std::net::SocketAddr;

use axum::{Json, Router, routing::get};

use serde::Serialize;

#[derive(Serialize)]
struct Message {
    status: String,
    message: String,
}

async fn get_user() -> Json<Message> {
    let response = Message {
        status: "sucess".to_string(),
        message: "Este é um retorno em JSON".to_string(),
    };
    Json(response)
}

async fn root() -> &'static str {
    "Bem vindo a API rust"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/user", get(get_user));
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    print!("Servidor rodando em http://{}", addr);
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap()
}
