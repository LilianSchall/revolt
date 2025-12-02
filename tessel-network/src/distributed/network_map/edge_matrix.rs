pub struct EdgeMatrix {
    links: Vec<Vec<bool>>,
    pings: Vec<Vec<u16>>,
}

impl EdgeMatrix {
    pub fn new(size: usize) -> Self {
        EdgeMatrix {
            links: vec![vec![false; size]; size],
            pings: vec![vec![0; size]; size],
        }
    }

    pub fn set_edge(&mut self, from: usize, to: usize, exists: bool) {
        if from < self.links.len() && to < self.links.len() {
            self.links[from][to] = exists;
            self.pings[from][to] = 0;
        }
    }

    pub fn set_ping(&mut self, from: usize, to: usize, ping: u16) {
        if from < self.pings.len() && to < self.pings.len() {
            self.pings[from][to] = ping;
        }
    }

    pub fn get_ping(&self, from: usize, to: usize) -> Option<u16> {
        if from < self.pings.len() && to < self.pings.len() && self.links[from][to] {
            let ping = self.pings[from][to];
            if (ping == 0) {
                return None;
            }
            Some(ping)
        } else {
            None
        }
    }

    pub fn has_edge(&self, from: usize, to: usize) -> bool {
        from < self.links.len() && to < self.links.len() && self.links[from][to]
    }

    pub fn add_node(&mut self) {
        let new_size = self.links.len() + 1;
        for row in &mut self.links {
            row.push(false);
            self.pings[row.len() - 1].push(0);
        }
        self.links.push(vec![false; new_size]);
        self.pings.push(vec![0; new_size]);
    }
}