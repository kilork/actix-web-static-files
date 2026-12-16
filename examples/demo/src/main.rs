use actix_web::{App, HttpServer};
use actix_web_static_files::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let bind = std::env::var("BIND").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    println!("Listening on http://{bind}");
    HttpServer::new(|| {
        let generated = generate();
        App::new().service(ResourceFiles::new("/", generated).resolve_not_found_to_root())
    })
    .bind(bind)?
    .run()
    .await
}
