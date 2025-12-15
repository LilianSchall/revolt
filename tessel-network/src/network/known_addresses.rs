use lazy_static::lazy_static;

lazy_static! {
    pub static ref BOOTSTRAP_NODES: Vec<NodeInfo> = vec![
        NodeInfo {
            name: "tessel.chat".into(),
            port: 7777,
        }
    ];
}