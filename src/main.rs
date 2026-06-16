use axum :: {
    extract:: {Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
    routing::{get, post},
    Json, Router,
};

use rand::{
    distr::Alphanumeric, 
    Rng,
};

use serde::{
    Deserialize,
    Serialize,
};

use tower_http::services::ServeDir;

use std::{
    collections::HashMap, 
    sync::{Arc, Mutex},
    fs, 
    env,
};

use sqlx::{
    PgPool,
    query,
    Row,
};
use dotenvy::dotenv;

#[derive(Clone, Serialize, Deserialize)]
struct UrlEntry{
    original_url: String,
    clicks: u32,
}

type UrlsMap = HashMap<String, UrlEntry>;

#[derive(Clone)]
struct AppState{
    urls: Arc<Mutex<UrlsMap>>,
    db:PgPool,
}


#[derive(Deserialize)]
struct ShortenRequest{
    url: String,
    alias: Option<String>,
}

#[derive(Serialize)]
struct ShortenResponse{
    short_url: String,
}

#[derive(Serialize)]
struct ErrorReponse {
    error: String,
}

fn load_urls()-> UrlsMap{
    let data = fs::read_to_string("db.json").unwrap_or_default();

    serde_json::from_str(&data).unwrap_or_default()
}

fn save_urls(urls: &UrlsMap){
    let json = serde_json::to_string_pretty(urls).unwrap();

    fs::write("db.json", json).unwrap();
}


#[tokio::main]
async fn main(){

    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL not set");

    let db = PgPool::connect(&database_url).await.unwrap();
    println!("Connected to PostgreSQL!");

    let state = AppState {
        urls: Arc::new(Mutex::new(load_urls())),
        db,
    };

    let app = Router::new()
    .route("/shorten", post(shorten_url))
    .route("/r/{code}", get(redirect_url))
    .route("/stats/{code}", get(stats))
    .fallback_service(ServeDir::new("static"))
    .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
    .await
    .unwrap();

    axum::serve(listener, app).await.unwrap();
}
async fn shorten_url(State(state): State<AppState>, Json(payload): Json<ShortenRequest>)-> impl IntoResponse{

    let code = match payload.alias {
        Some(alias) => alias,

        None => rand::rng()
        .sample_iter(&Alphanumeric)
        .take(6)
        .map(char::from)
        .collect(),
    };

    query(
        "
        INSERT INTO urls (
            short_code,
            original_url
        )
        VALUES ($1,$2)
    "
    )
    .bind(&code)
    .bind(&payload.url)
    .execute(&state.db)
    .await
    .unwrap();

    let mut urls = state.urls.lock().unwrap();

    if urls.contains_key(&code) {
        return (
            StatusCode::CONFLICT,

            Json(
                ErrorReponse{
                    error: "Alias already exists".to_string(),
                }
            )
        ).into_response();
    }

    urls.insert(
        code.clone(),
        UrlEntry {
        original_url: payload.url,
        clicks: 0,
        }
    );

    save_urls(&urls);
    
    Json(
        ShortenResponse{
            short_url: format!("http://localhost:3000/r/{}", code),
        }
    ).into_response()
}

async fn redirect_url(State(state): State<AppState>, Path(code): Path<String>) -> impl IntoResponse {
     
     let row =
    sqlx::query(
    "
    UPDATE urls
    SET clicks = clicks + 1
    WHERE short_code = $1
    RETURNING original_url
    "
    )
    .bind(&code)
    .fetch_optional(&state.db)
    .await
    .unwrap();

    if let Some(row) = row {
        let original_url:String =
            row.get("original_url");

        Redirect::temporary(&original_url).into_response()
    }
       
    else {
        (
            StatusCode::NOT_FOUND,
            "URL not found"
        ).into_response()

    }
}

async fn stats(State(state): State<AppState>, Path(code): Path<String>)-> impl IntoResponse{

    let urls = state.urls.lock().unwrap();

    if let Some(entry) = urls.get(&code){
        Json(entry.clone()).into_response()
    }
    else {
         (
            StatusCode::NOT_FOUND,
            "Short code not found",
        )
            .into_response()
    }
}
