use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::User;

pub async fn show(auth: Auth<User>) -> laravel::Result<Redirect> {
    if auth.user().await?.is_some() {
        return Ok(Redirect::to("/dashboard"));
    }
    Ok(Redirect::to("/login"))
}
