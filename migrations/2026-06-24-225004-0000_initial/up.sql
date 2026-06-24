-- Your SQL goes here
create table problems(
    id integer primary key not null,
    title text not null,
    category text not null,
    link text not null,
    difficulty integer not null
)
