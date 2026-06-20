mod api;
mod model;
mod repository;

use api::task::{
    get_task, submit_task, start_task, complete,get_tasks
};

use actix_web::{HttpServer, App, web::Data, middleware::Logger};
use repository::db::DDBRepository;

#[actix_web::main]
async fn main() ->std::io::Result<()> {
    std::env::set_var("RUST_LOG", "debug");
    std::env::set_var("RUST_BACKTRACE", "1");
    env_logger::init();

    let db = DDBRepository::init()
        .await
        .expect("UNABLE TO CONNECT TO DATABASE");
    let data_db = Data::new(db);
    HttpServer::new(move || {
        let logger = Logger::default();
        App::new()
            .wrap(logger)
            .service(get_task)
            .service(submit_task)
            .service(start_task)
            .service(complete)
            .service(get_tasks)
            .app_data(data_db.clone())
    })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}