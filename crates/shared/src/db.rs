#![allow(unused)]
use anyhow::Result;
use dotenvy::dotenv;
use sqlx::{Row, postgres::{PgPool, PgPoolOptions, PgRow}};
use uuid::Uuid;
use std::env;

pub async fn get_db() -> Result<PgPool, sqlx::Error> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env file");

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    Ok(PgPool::connect(&database_url).await?)
}

pub async fn show_trades(pool: &PgPool) -> Result<(), sqlx::Error> {
    let rows = sqlx::query("SELECT * FROM trades")
        .fetch_all(pool)
        .await?;

    for row in rows {
        println!("Trade: {:#?}", row);
    }

    Ok(())
}