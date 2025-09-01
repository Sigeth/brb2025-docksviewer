use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::BufReader;
use std::sync::Mutex;
use actix_web::{web, HttpRequest, HttpResponse};
use tera::{Context, Tera};
use base64::{Engine, prelude::BASE64_STANDARD};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct Boat {
    name: String,
    image_url: String,
    status: String,
    desc_url: String,
    infos: HashMap<String, String>
}

fn init_boats() -> Result<Vec<Boat>, Box<dyn Error>> {
    let file = File::open("boats.json")?;
    let reader = BufReader::new(file);
    let boats = serde_json::from_reader(reader)?;
    Ok(boats)
}

pub async fn admin_page(
    req: HttpRequest,
    tera: web::Data<Mutex<Tera>>
) -> HttpResponse {
    let mut context = Context::new();
    match req.cookie("auth") {
        Some(cookie) => {
            match BASE64_STANDARD.decode(cookie.value().to_string()) {
                Ok(decoded) => match String::from_utf8(decoded) {
                    Ok(auth) => {
                        if auth == format!("admin:{}", std::env::var("ADMIN_PASSWORD").unwrap()) {
                            match init_boats() {
                                Ok(boats) => context.insert("boats", &boats),
                                Err(_) => context.insert::<Vec<Boat>, &str>("boats", &vec![])
                            }
                            let body = tera.lock().unwrap().render("admin.html", &context).unwrap_or_else(|e| e.to_string());
                            HttpResponse::Ok().body(body)
                        } else {
                            let body = tera.lock().unwrap().render("unauthorized.html", &context).unwrap_or_else(|e| e.to_string());
                            HttpResponse::Unauthorized().body(body)
                        }
                    },
                    Err(_) => {
                        let body = tera.lock().unwrap().render("unauthorized.html", &context).unwrap_or_else(|e| e.to_string());
                        HttpResponse::Unauthorized().body(body)
                    }
                },
                Err(_) => {
                    let body = tera.lock().unwrap().render("unauthorized.html", &context).unwrap_or_else(|e| e.to_string());
                    HttpResponse::Unauthorized().body(body)
                }
            }
        },
        None => {
            let body = tera.lock().unwrap().render("unauthorized.html", &context).unwrap_or_else(|e| e.to_string());
            HttpResponse::Unauthorized().body(body)
        }
    }
}