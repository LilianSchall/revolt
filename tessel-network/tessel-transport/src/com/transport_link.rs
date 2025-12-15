use std::net::UdpSocket;

pub struct TransportLink {
    destination: NodeInfo,
    socket: UdpSocket,
}

impl TransportLink {
    pub fn new(destination: NodeInfo) -> Self {
        // Start and complete a UDP hole punching process here
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
        socket.send_to(&[0], destination).unwrap(); // Initial packet to open NAT
        socket.recv_from(&mut [0u8; 1]).unwrap(); // Wait for response to confirm hole punching

    }

    pub fn send(&self, data: &[u8]) -> Result<usize, String> {
        self.socket.send_to(data, self.destination).map_err(|e| e.to_string())
    }
}