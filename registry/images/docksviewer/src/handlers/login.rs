use std::sync::Mutex;
use actix_web::{web, HttpResponse};
use actix_web::http::header;
use serde::Deserialize;
use tera::{Context, Tera};
use base64::{Engine, prelude::BASE64_STANDARD};

#[derive(Deserialize)]
pub struct LoginQuery {
    username: Option<String>,
    password: Option<String>,
}

pub async fn login_get(
    tera: web::Data<Mutex<Tera>>,
) -> HttpResponse {
    let mut context = Context::new();
    context.insert("error", &false);
    let body = tera.lock().unwrap().render("login.html", &context).unwrap_or_else(|e| e.to_string());
    HttpResponse::Ok().body(body)
}

pub async fn login_post(
    tera: web::Data<Mutex<Tera>>,
    login: web::Form<LoginQuery>,
) -> HttpResponse {
    let mut context = Context::new();
    let login = login.into_inner();
    let auth: String = match login.username {
        Some(username) => match login.password {
            Some(password) => {
                if username == "admin" && password == std::env::var("ADMIN_PASSWORD").unwrap() {
                    format!("{}:{}", username, password)
                } else {
                    String::new()
                }
            },
            None => String::new()
        },
        None => String::new()
    };
    
    if !auth.is_empty() {
        let auth_header = BASE64_STANDARD.encode(auth);
        HttpResponse::Found()
            .append_header((header::LOCATION, "/admin"))
            .append_header((header::SET_COOKIE, format!("auth={}", auth_header)))
            .finish()
    } else {
        context.insert("error", &true);
        let body = tera.lock().unwrap().render("login.html", &context).unwrap_or_else(|e| e.to_string());
        HttpResponse::Ok().body(body)
    }
}
