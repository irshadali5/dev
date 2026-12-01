use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use std::io::{self, Read};

fn main() {
    let password = match std::env::args().nth(1) {
        Some(arg) if !arg.is_empty() => arg,
        _ => {
            let mut input = String::new();
            if let Err(err) = io::stdin().read_to_string(&mut input) {
                eprintln!("Failed to read password from stdin: {err}");
                std::process::exit(1);
            }
            let trimmed = input.trim_end_matches(&['\r', '\n'][..]).to_string();
            if trimmed.is_empty() {
                eprintln!("Usage: hasher <password> (or pipe password via stdin)");
                std::process::exit(1);
            }
            trimmed
        }
    };

    let salt = SaltString::generate(&mut OsRng);
    match Argon2::default().hash_password(password.as_bytes(), &salt) {
        Ok(hash) => println!("{hash}"),
        Err(err) => {
            eprintln!("Password hashing failed: {err}");
            std::process::exit(1);
        }
    }
}
