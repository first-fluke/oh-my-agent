// `#[sqlx::test]` gives every test an empty database of its own with the migrations
// applied. It needs PostgreSQL, and DATABASE_URL with a user who may create databases.
mod auth;
mod common;
mod resources;
mod rules;
