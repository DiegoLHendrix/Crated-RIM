pub mod location;

pub enum SearchKey<'a> {
    Name(&'a str),
    Id(i64),
}
