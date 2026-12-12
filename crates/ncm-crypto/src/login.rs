use md5::{Digest, Md5};

/// Compute the lowercase MD5 digest used by password login endpoints.
pub fn md5_password(password: &str) -> String {
    hex::encode(Md5::digest(password.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_password_as_lowercase_hex() {
        assert_eq!(md5_password("password"), "5f4dcc3b5aa765d61d8327deb882cf99");
    }
}
