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
};

#[derive(Clone, Serialize, Deserialize)]
struct UrlEntry{
    original_url: String,
    clicks: u32,
}


#[derive(Clone)]
struct AppState{
    urls: Arc<Mutex<HashMap<String, UrlEntry>>>,
}


#[derive(Deserialize)]
struct ShortenRequest{
    url: String,
}

#[derive(Serialize)]
struct ShortenResponse{
    short_url: String,
}

#[tokio::main]
async fn main(){
    let state = AppState {
        urls: Arc::new(Mutex::new(HashMap::new())),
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
async fn shorten_url(State(state): State<AppState>, Json(payload): Json<ShortenRequest>)-> Json<ShortenResponse>{
    let code: String = rand::rng()
    .sample_iter(&Alphanumeric)
    .take(6)
    .map(char::from)
    .collect();

    state
    .urls
    .lock()
    .unwrap()
    .insert(
        code.clone(), 
        UrlEntry { 
            original_url: payload.url, 
            clicks: 0, 
        }
    );

    Json(
        ShortenResponse{
            short_url: format!("http://localhost:3000/r/{}", code),
        }
    )
}

async fn redirect_url(State(state): State<AppState>, Path(code): Path<String>) -> impl IntoResponse {
    let mut urls = state.urls.lock().unwrap();

    if let Some(entry) = urls.get_mut(&code){
        entry.clicks += 1;
        Redirect::temporary(&entry.original_url).into_response()
    }
    else {
        (StatusCode::NOT_FOUND, "URL not found").into_response()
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
