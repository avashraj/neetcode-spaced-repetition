-- Your SQL goes here
create table problems(
    id integer primary key not null,
    title text not null,
    category text not null,
    url text not null,
    difficulty integer not null,
    inserted_at text not null,
    updated_at text not null
)
