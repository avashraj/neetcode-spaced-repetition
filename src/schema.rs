// @generated automatically by Diesel CLI.

diesel::table! {
    problems (id) {
        id -> Integer,
        title -> Text,
        category -> Text,
        url -> Text,
        difficulty -> Integer,
        inserted_at -> Text,
        updated_at -> Text,
    }
}
