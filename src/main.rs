mod schema;
use chrono;
use diesel::insert_into;
use diesel::prelude::*;
use schema::problems::dsl::*;

pub fn establish_connection() -> SqliteConnection {
    let db_url = "sqlite.db";
    SqliteConnection::establish(&db_url)
        .unwrap_or_else(|_| panic!("Error Connecting to {}", db_url))
}

fn insert(
    conn: &mut SqliteConnection,
    title_: &str,
    category_: &str,
    url_: &str,
    difficulty_: i32,
) -> Result<(), diesel::result::Error> {
    let now = chrono::Utc::now().to_rfc3339();
    insert_into(problems)
        .values((
            title.eq(title_),
            category.eq(category_),
            url.eq(url_),
            difficulty.eq(difficulty_),
            inserted_at.eq(&now),
            updated_at.eq(&now),
        ))
        .execute(conn)?;
    Ok(())
}

fn main() {
    println!("hello puter");

    let conn = &mut establish_connection();

    let title_ = "Two Sum";
    let category_ = "Array";
    let url_ = "https://neetcode.io/problems/two-integer-sum/question?list=blind75";
    let difficulty_ = 1;

    insert(conn, &title_, &category_, &url_, difficulty_);
}
