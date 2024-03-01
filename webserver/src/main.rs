use rocket::get;
use rocket::http::Method;
use rocket::routes;
use rocket_cors::{AllowedHeaders, AllowedOrigins};

#[get("/")]
fn hello_server() -> &'static str {
    "Hello, Rocket"
}

#[get("/<name>")]
fn hello_user(name: &str) -> String {
    format!("Hello, {name}!")
}

#[get("/add/<a>/<b>")]
fn add_numbers(a: i32, b: i32) -> String {
    let res = a + b;
    format!("{}", res)
}

#[rocket::main]
async fn main() {
    let cors = rocket_cors::CorsOptions {
        allowed_origins: AllowedOrigins::all(),
        allowed_methods: vec![Method::Get, Method::Post, Method::Put, Method::Delete]
            .into_iter()
            .map(From::from)
            .collect(),
        allowed_headers: AllowedHeaders::all(),
        allow_credentials: true,
        ..Default::default()
    }
    .to_cors()
    .expect("Error creating CORS middleware");

    rocket::build()
        .attach(cors)
        .mount("/", routes![hello_server, hello_user, add_numbers])
        .launch()
        .await
        .unwrap();
}
