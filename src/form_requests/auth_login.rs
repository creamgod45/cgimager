use laravel::hash::Password;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterForm {
    #[validate(required, string)]
    pub username: String,
    #[transform(lowercase)]
    #[validate(required, string, email, max_length(254), unique(User::email))]
    pub email: String,
    #[validate(required, confirmed)]
    pub password: Password,
}
