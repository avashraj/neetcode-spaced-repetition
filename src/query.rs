use super::schema::problems::dsl::*;

use chrono;
use diesel::insert_into;
use diesel::prelude::*;

#[allow(dead_code)]
pub fn establish_connection() -> SqliteConnection {
    let db_url = "sqlite.db";
    SqliteConnection::establish(&db_url)
        .unwrap_or_else(|_| panic!("Error Connecting to {}", db_url))
}

#[allow(dead_code)]
pub fn insert_new_problem(
    conn: &mut SqliteConnection,
    title_: &str,
    url_: &str,
    difficulty_: i32,
) -> Result<(), diesel::result::Error> {
    let now = chrono::Utc::now().naive_utc().to_string();
    insert_into(problems)
        .values((
            title.eq(title_),
            url.eq(url_),
            difficulty.eq(difficulty_),
            inserted_at.eq(&now),
            updated_at.eq(&now),
        ))
        .execute(conn)?;
    Ok(())
}

#[allow(dead_code)]
pub fn find_best_problem(
    conn: &mut SqliteConnection,
) -> Result<Vec<(i32, String, String, i32)>, diesel::result::Error> {
    let today: String = chrono::Utc::now().date_naive().to_string();
    let problem = problems
        .select((id, title, url, difficulty))
        .filter(updated_at.not_like(format!("{}%", today)))
        .order((difficulty.desc(), updated_at.asc()))
        .limit(1)
        .load::<(i32, String, String, i32)>(conn);

    return problem;
}

#[allow(dead_code)]
pub fn get_problems_done_today(conn: &mut SqliteConnection) -> Result<i64, diesel::result::Error> {
    let today: String = chrono::Utc::now().date_naive().to_string();
    let amount: i64 = problems
        .filter(updated_at.like(format!("{}%",today)))
        .count()
        .get_result(conn)?;
    Ok(amount)
}

#[allow(dead_code)]
pub fn update_completed_problem(
    search_id: i32,
    new_difficulty: i32,
    conn: &mut SqliteConnection,
) -> Result<(), diesel::result::Error> {
    let today: String = chrono::Utc::now().naive_utc().to_string();

    diesel::update(problems)
        .filter(id.eq(search_id))
        .set((difficulty.eq(new_difficulty), updated_at.eq(today)))
        .execute(conn)?;
    Ok(())
}
