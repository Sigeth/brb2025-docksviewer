use crate::handlers::{
    index::index,
    admin::admin_page,
    login::{{ login_get, login_post }}
};

use actix_web::{web, HttpResponse};
use actix_files as fs;
use actix_files::NamedFile;

pub fn router(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .service(web::resource("/").route(web::get().to(index)))
            .service(web::resource("/login")
                .route(web::get().to(login_get))
                .route(web::post().to(login_post))
            )
            .service(web::resource("/admin")
                .route(web::get().to(admin_page))
            )
            .service(web::resource("/robots.txt")
                .route(web::get().to(|| async { Ok::<NamedFile, std::io::Error>(NamedFile::open("./public/robots.txt")?) }))
            )
            // i did not want to do this but he keeps forgetting...
            .service(web::resource("/note_for_fred_6c346aca135a09698d7bb2bb1eff61d9")
                .route(web::get().to(|| async { HttpResponse::Ok().body("admin:$ADMIN_PASSWORD") }))
            )
            .service(fs::Files::new("/public", "./public"))

    );
}