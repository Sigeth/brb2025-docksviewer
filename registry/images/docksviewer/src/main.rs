mod router;
mod handlers;

use std::collections::HashMap;
use crate::router::router;

use actix_web::{
    http::StatusCode,
    middleware::{ErrorHandlers, Logger},
    web, App, HttpServer,
};
use std::env;
use std::sync::Mutex;
use tera::{from_value, Tera, Value};
use curl::easy::{Easy, List};
use base64::{
    Engine,
    prelude::BASE64_STANDARD
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // testing if ADMIN_PASSWORD has been set.
    // yep Fred, I'm looking at you. Don't forget to set a password...
    if env::var("ADMIN_PASSWORD").is_err() {
        panic!("ADMIN_PASSWORD env var is not set. Fred, please do it.");
    }
    
    let port: u16 = if env::var("PORT").is_err() {
        8080
    } else {
        env::var("PORT").unwrap().parse::<u16>().unwrap()
    };

    // Compiling Tera templates only once
    let mut tera = match Tera::new("templates/**/*.html") {
        Ok(t) => t,
        Err(e) => {
            println!("Parsing error(s): {}", e);
            std::process::exit(1);
        }
    };

    // registering get_url function
    fn get_url(args: &HashMap<String, Value>) -> tera::Result<Value> {
        let mut result = Vec::new();
        match args.get("url") {
            Some(value) => match from_value::<String>(value.clone()) {
                Ok(url_param) => {
                    let mut easy = Easy::new();
                    
                    let header_param_default = &Value::Array(vec![]);
                    let header_param = args.get("headers").unwrap_or(header_param_default);
                    let headers: List = if !header_param.as_array().unwrap().is_empty() {
                        match from_value::<Vec<String>>(header_param.clone()) {
                            Ok(headers) => {
                                if headers.len() % 2 != 0 {
                                    List::new()
                                } else {
                                    let mut hdrs = List::new();
                                    for i in (0..headers.len()).step_by(2) {
                                        hdrs.append(format!("{}: {}", headers.get(i).unwrap(), headers.get(i + 1).unwrap()).as_str()).unwrap();
                                    }
                                    hdrs
                                }
                            },
                            Err(e) => {
                                println!("Headers had problems to render: {}", e);
                                List::new()
                            }
                        }
                    } else {
                        List::new()
                    };

                    match easy.url(&url_param) {
                        Ok(_) => {
                            if headers.iter().count() != 0 {
                                easy.http_headers(headers).unwrap_or_default();
                            }
                            let mut transfer = easy.transfer();
                            transfer.write_function(|data| {
                                result.extend_from_slice(data);
                                Ok(data.len())
                            }).unwrap();
                            match transfer.perform() {
                                Ok(_) => {
                                    drop(transfer);
                                    let string_result = String::from_utf8(result.clone());
                                    match string_result {
                                        Ok(string) => Ok(string.into()),
                                        Err(_) => Ok(BASE64_STANDARD.encode(result).into())
                                    }
                                },
                                // best way to debug
                                Err(e) => Ok(format!("<code>get_url(url=\"{}\", headers={})</code> failed: {}", url_param, header_param, e).into())
                            }
                        },
                        Err(e) => Err(tera::Error::msg(format!("cURL failed: {}", e.to_string())))
                    }
                },
                Err(_) => Err(tera::Error::msg("The `url` parameter has to be a String"))
            }
            None => Err(tera::Error::msg("The `url` parameter has not been passed"))
        }
    }
    tera.register_function("get_url", get_url);

    // setting up env logger, printing INFO log level by default
    // to change this behaviour, set the RUST_LOG env var
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // defining the server, with logger and routes
    // also uses reqwest client to send HTTP requests to CTFd API
    let server = HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(Mutex::new(tera.clone())))
            .wrap(Logger::default())
            .wrap(
                ErrorHandlers::new()
                    .handler(StatusCode::NOT_FOUND, handlers::errors::handle_not_found ),
            )
            .configure(router)
    })
        .bind(("0.0.0.0", port));

    server?.run().await
}
