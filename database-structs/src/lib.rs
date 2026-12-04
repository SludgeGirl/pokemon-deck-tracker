use std::str::FromStr;

use argon2::{Argon2, Params, PasswordHasher};
use chrono::{DateTime, Days, Utc};
use rand::{RngExt, distr::Alphanumeric, rngs::StdRng};
use welds::WeldsModel;

#[derive(Debug, WeldsModel, Clone)]
#[welds(table = "official_cards")]
pub struct OfficialCard {
    #[welds(primary_key)]
    pub id: i32,
    pub set: String,
    pub name: String,
    pub number: Option<String>,
    pub rarity: Option<String>,
    pub released: String,
    pub picture: Option<String>,
    pub card_type: String,
}

#[derive(WeldsModel, Clone)]
#[welds(table = "users")]
#[welds(HasMany(sessions, Session, "sessions"))]
pub struct User {
    #[welds(primary_key)]
    pub id: i32,
    pub email: String,
    pub password: PasswordHash,
    pub salt: Salt,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, sqlx::Type)]
#[sqlx(transparent)]
pub struct Salt(String);

impl FromStr for Salt {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Salt(s.to_string()))
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, sqlx::Type)]
#[sqlx(transparent)]
pub struct PasswordHash(String);

impl User {
    pub fn hash_password(password: &str) -> (PasswordHash, Salt) {
        let argon2 = Argon2::new(
            argon2::Algorithm::Argon2id,
            argon2::Version::V0x13,
            Params::default(),
        );
        let mut rng: StdRng = rand::make_rng();
        let salt_string: String = (0..16).map(|_| rng.sample(Alphanumeric) as char).collect();
        let salt = Salt(salt_string);
        let hash = argon2
            .hash_password([&salt.0, password].concat().as_bytes())
            .unwrap()
            .to_string();
        (PasswordHash(hash), salt)
    }
}

#[derive(Debug, WeldsModel, Clone)]
#[welds(table = "sessions")]
#[welds(BelongsTo(user, User, "id"))]
pub struct Session {
    #[welds(primary_key)]
    pub id: i32,
    pub session_id: String,
    pub expiry: DateTime<Utc>,
    pub user_id: i32,
    pub ip: String,
}

impl Session {
    pub fn create(user_id: i32, ip: String) -> Self {
        let mut rng: StdRng = rand::make_rng();
        let session_id: String = (0..64).map(|_| rng.sample(Alphanumeric) as char).collect();

        Session {
            id: 0,
            session_id: session_id,
            expiry: Utc::now().checked_add_days(Days::new(1)).unwrap(),
            user_id: user_id,
            ip: ip,
        }
    }
}
