extern crate diesel;

use diesel::dsl::{count, max, sum};
use diesel::*;

table! {
    users {
        id -> Integer,
        name -> Text,
    }
}

fn main() {
    use self::users::dsl::*;

    let mut conn = SqliteConnection::establish(":memory:").unwrap();

    // aggregate functions cannot take another aggregate expression as argument
    let _ = users.select(max(count(id))).load::<Option<i64>>(&mut conn);
    //~^ ERROR: mixing aggregate and not aggregate expressions is not allowed in SQL
    //~| ERROR: mixing aggregate and not aggregate expressions is not allowed in SQL

    let _ = users
        .group_by(name)
        .select((name, sum(max(id))))
        .load::<(String, Option<i64>)>(&mut conn);
    //~^^ ERROR: mixing aggregate and not aggregate expressions is not allowed in SQL
}
