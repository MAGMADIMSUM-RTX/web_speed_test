use actix_files::Files;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use actix_cors::Cors;

#[get("/api/download")]
async fn download_test() -> impl Responder {
    // Return 10MB of data
    let size = 10 * 1024 * 1024; 
    let data = vec![0u8; size];
    HttpResponse::Ok()
        .content_type("application/octet-stream")
        .body(data)
}

#[post("/api/upload")]
async fn upload_test(body: web::Bytes) -> impl Responder {
    let size = body.len();
    HttpResponse::Ok().body(format!("Received {} bytes", size))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    log::info!("Starting server at http://0.0.0.0:8080");

    HttpServer::new(|| {
        let cors = Cors::permissive();

        App::new()
            .wrap(cors)
            .app_data(web::PayloadConfig::new(20 * 1024 * 1024))
            .service(download_test)
            .service(upload_test)
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
