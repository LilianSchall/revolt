use revault_secure_message::scheme::DecryptionScheme;
pub struct Sender {
    pub username: String,
    pub decryption_scheme: DecryptionScheme,
}

impl Sender {
    pub fn new(username: String, decryption_scheme: DecryptionScheme) -> Self {
        Sender {
            username,
            decryption_scheme,
        }
    }
}