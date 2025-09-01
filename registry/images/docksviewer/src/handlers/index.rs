use std::sync::Mutex;
use actix_web::{web, HttpResponse};
use tera::{Context, Tera};


pub async fn index(
    tera: web::Data<Mutex<Tera>>,
) -> HttpResponse {
    let context = Context::new();
    let body = tera.lock().unwrap().render("index.html", &context).unwrap_or_else(|e| e.to_string());
    HttpResponse::Ok().body(body)
}