pub mod users;

pub async fn index() -> &'static str {
    "Home"
}

pub async fn about() -> &'static str {
    "About"
}
