use revault_secure_message::scheme::EncryptionScheme;

pub struct Receiver {
    pub username: String,
    pub encryption_scheme: EncryptionScheme,
}

impl Receiver {
    pub fn new(username: String, encryption_scheme: EncryptionScheme) -> Self {
        Receiver {
            username,
            encryption_scheme,
        }
    }
}