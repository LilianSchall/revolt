use uuid::Uuid;

pub struct NodeInfo {
    pub uuid: Uuid,
    pub address: String,
    pub port: u16,
}

impl NodeInfo {
    pub fn new(uuid: Uuid, address: String, port: u16) -> Self {
        NodeInfo {
            uuid,
            address,
            port,
        }
    }

    pub fn from_database(address: String, port: u16) -> Option<Self> {
        None
    }

    pub fn new_random(address: String, port: u16) -> Self {
        Self::new(Uuid::new_v4(), address, port)
    }
}

