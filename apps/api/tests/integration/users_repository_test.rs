use api::domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id;
use diesel::{Connection, PgConnection};

use crate::integration::support::{boot_postgres, migrate};

#[tokio::test]
async fn find_or_create_creates_then_reuses_the_same_user() {
    let (_postgres, url) = boot_postgres().await;
    migrate(&url);
    let mut connection = PgConnection::establish(&url).unwrap();

    let first = find_or_create_by_auth_user_id(&mut connection, "auth_user_abc").unwrap();
    let second = find_or_create_by_auth_user_id(&mut connection, "auth_user_abc").unwrap();

    assert_eq!(first.id, second.id);
    assert_eq!(first.auth_user_id, "auth_user_abc");
}

#[tokio::test]
async fn find_or_create_isolates_distinct_auth_users() {
    let (_postgres, url) = boot_postgres().await;
    migrate(&url);
    let mut connection = PgConnection::establish(&url).unwrap();

    let one = find_or_create_by_auth_user_id(&mut connection, "auth_user_one").unwrap();
    let two = find_or_create_by_auth_user_id(&mut connection, "auth_user_two").unwrap();

    assert_ne!(one.id, two.id);
}
