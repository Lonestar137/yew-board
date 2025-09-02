use serde::Deserialize;
use serde_yaml;
use std::fs::File;

#[derive(Debug, Deserialize)]
pub struct Settings {
    enabled: bool,
}

#[derive(Debug, Deserialize)]
pub struct Service {
    enabled: bool,
    running: bool,
}

#[derive(Debug, Deserialize)]
pub struct Node {
    services: std::collections::HashMap<String, Service>,
}

#[derive(Debug, Deserialize)]
pub struct System {
    nodes: std::collections::HashMap<String, Node>,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    settings: Settings,
    systems: std::collections::HashMap<String, System>,
}

#[derive(Debug)]
pub struct DataLoader {}
trait Testing {
    fn xyz() {}
}

impl Testing for DataLoader {
    fn xyz() {
        todo!();
    }
}

pub fn read() {
    let file = File::open("data.yaml").unwrap();
    let config: Config = serde_yaml::from_reader(file).unwrap();

    println!("{:?}", config);
}
