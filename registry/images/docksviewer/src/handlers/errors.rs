use std::sync::Mutex;
use actix_web::dev::{ServiceResponse};
use actix_web::http::header;
use actix_web::middleware::ErrorHandlerResponse;
use actix_web::{web, Result};
use tera::{{Tera, Context }};
use urlencoding::decode;
use rand::seq::SliceRandom;

pub fn handle_not_found<B>(mut res: ServiceResponse<B>) -> Result<ErrorHandlerResponse<B>> {
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("text/html"),
    );

    let (req, res) = res.into_parts();

    let mut tera = req.app_data::<web::Data<Mutex<Tera>>>().unwrap().lock().unwrap();
    let mut context = Context::new();
    
    // if the guy types a space I don't want this to be ugly
    let mut error_messages = match decode(req.path()){
        Ok(page) => vec![
                format!("Page {} not found", page),
                format!("Oh no, page {} not found!\nAnyway...", page),
                format!("Like an unpatched system, this page is missing something important : {}", page),
                format!("Page {} took a wrong turn at the proxy server.", page),
                format!("Oops! Our firewall didn’t think you needed {}", page),
                format!("Page {} not found. Have you tried turning it off and on again?", page),
                format!("Page {} not found. Did you mean /help ?", page),
                format!("Page {} not found. RTFM.", page),
                format!("Page {} not found. Maybe it’s hiding in an encrypted container?", page),
                format!("Sorry, I cannot display the content of {} as it goes against OpenAI's content policy.", page),
                format!("{} more like /dev/null right now...", page),
                format!("Knock knock. Who's there ? Definitely not {}", page),
                format!("We asked {} to come here but it's on vacation...", page),
            ],
        Err(_) => vec![String::from("Unexpected error happened")]
    };

    let mut rng = rand::rng();
    error_messages.shuffle(&mut rng);
    let error_msg = &error_messages[0];
    context.insert(
        "error_message",
        &tera.render_str(error_msg, &context).unwrap_or_else(|_| String::from("Unexpected error happened"))
    );

    let res = res.set_body(
        tera.render("not_found.html", &context).unwrap()
    );
    drop(tera);

    let res = ServiceResponse::new(req, res)
        .map_into_boxed_body()
        .map_into_right_body();

    Ok(ErrorHandlerResponse::Response(res))
}