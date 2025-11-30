use ecies::SecretKey;
pub struct DecryptionScheme {
    pub secret_key: Vec<u8>,
}

impl DecryptionScheme {
    pub fn new(sk: SecretKey) -> Self {
        DecryptionScheme { secret_key: sk.as_bytes().to_vec() }
    }

    pub fn decrypt(&self, ciphertext: &[u8]) -> Vec<u8> {
        ecies::decrypt(&self.secret_key, ciphertext).expect("decryption failed")
    }
}