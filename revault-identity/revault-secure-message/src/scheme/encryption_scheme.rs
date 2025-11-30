use ecies::PublicKey;
pub struct EncryptionScheme {
    pub public_key: Vec<u8>,
}

impl EncryptionScheme {
    pub fn new(pk: PublicKey) -> Self {
        EncryptionScheme {
            public_key: pk.as_bytes().to_vec(),
        }
    }

    pub fn encrypt(&self, plaintext: &[u8]) -> Vec<u8> {
        ecies::encrypt(&self.public_key, plaintext).expect("encryption failed")
    }
}