use askama::Template;
use axum::{
    extract::{Form, Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Router,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::AppState;

// ============ Helper for Askama templates ============

struct HtmlTemplate<T>(T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template: {}", err),
            )
                .into_response(),
        }
    }
}

// ============ Templates ============

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate;

#[derive(Template)]
#[template(path = "partials/counter.html")]
pub struct CounterTemplate {
    pub count: i32,
}

#[derive(Template)]
#[template(path = "partials/greeting.html")]
pub struct GreetingTemplate {
    pub name: String,
}

#[derive(Template)]
#[template(path = "partials/todos.html")]
pub struct TodosTemplate {
    pub todos: Vec<String>,
}

// ============ Form Data ============

#[derive(Deserialize)]
pub struct GreetForm {
    name: String,
}

#[derive(Deserialize)]
pub struct TodoForm {
    task: String,
}

// ============ Handlers ============

pub async fn index() -> impl IntoResponse {
    HtmlTemplate(IndexTemplate)
}

pub async fn get_counter(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let count = state.counter.load(std::sync::atomic::Ordering::SeqCst);
    HtmlTemplate(CounterTemplate { count })
}

pub async fn increment_counter(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let count = state.counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    HtmlTemplate(CounterTemplate { count })
}

pub async fn decrement_counter(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let count = state.counter.fetch_sub(1, std::sync::atomic::Ordering::SeqCst) - 1;
    HtmlTemplate(CounterTemplate { count })
}

pub async fn greet(Form(form): Form<GreetForm>) -> impl IntoResponse {
    HtmlTemplate(GreetingTemplate { name: form.name })
}

pub async fn get_todos(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let todos = state.todos.lock().unwrap().clone();
    HtmlTemplate(TodosTemplate { todos })
}

pub async fn add_todo(
    State(state): State<Arc<AppState>>,
    Form(form): Form<TodoForm>,
) -> impl IntoResponse {
    {
        let mut todos = state.todos.lock().unwrap();
        todos.push(form.task);
    }
    let todos = state.todos.lock().unwrap().clone();
    HtmlTemplate(TodosTemplate { todos })
}

pub async fn delete_todo(
    State(state): State<Arc<AppState>>,
    Path(index): Path<usize>,
) -> impl IntoResponse {
    {
        let mut todos = state.todos.lock().unwrap();
        if index < todos.len() {
            todos.remove(index);
        }
    }
    let todos = state.todos.lock().unwrap().clone();
    HtmlTemplate(TodosTemplate { todos })
}

// ============ Router ============

pub fn web_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(index))
        .route("/counter", get(get_counter))
        .route("/counter/increment", post(increment_counter))
        .route("/counter/decrement", post(decrement_counter))
        .route("/greet", post(greet))
        .route("/todos", get(get_todos).post(add_todo))
        .route("/todos/{index}", delete(delete_todo))
}
