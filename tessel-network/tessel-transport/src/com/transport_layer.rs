use super::TransportLink;

pub struct TransportLayer {
    links: Vec<TransportLink>,
}

impl TransportLayer {
    pub fn new() -> Option<Self> {
        Some(TransportLayer { links: Vec::new() })
    }

    pub fn add_link(&mut self, destination: NodeInfo) {
        self.links.push(TransportLink::new(destination));
    }

    pub fn send_data(&self, data: &[u8], destination: &NodeInfo) -> Result<(), String> {
        for link in &self.links {
            if link.destination == *destination {
                return link.send(data);
            }
        }
        Err("No transport link to destination".into())
    }
}
