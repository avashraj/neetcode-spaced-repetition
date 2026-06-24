// @generated automatically by Diesel CLI.

diesel::table! {
    problems (id) {
        id -> Integer,
        title -> Text,
        category -> Text,
        link -> Text,
        difficulty -> Integer,
    }
}
