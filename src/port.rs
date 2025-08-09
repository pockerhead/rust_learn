use std::{net::TcpStream, time::Duration};

pub struct Port {
	pub port: u16,
	pub is_free: bool,
}

impl Port {
	pub fn new(port: u16) -> Self {
		Self { port, is_free: false }
	}

	pub fn scan_is_free(&mut self) -> bool {
		let addr = format!("127.0.0.1:{}", self.port);
		match TcpStream::connect_timeout(&addr.parse().unwrap(), Duration::from_millis(100)) {
			Ok(_) => {
				self.is_free = false;
				false
			},
			Err(_) => {
				self.is_free = true;
				true
			},
		}
	}
}