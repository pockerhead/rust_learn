extern crate rayon;

mod port;
use port::Port;
use rayon::prelude::*;

fn main() {
	let mut ports: Vec<Port> = (0..65535).map(|port| Port::new(port)).collect();
	println!("Scanning ports...");
	let free_ports		 = ports.par_iter_mut().fold(|| Vec::new(), |mut acc, port| {
		if port.scan_is_free() {
			acc.push(port.port);
		}
		acc
	}).collect::<Vec<_>>();
	println!("Free ports: {:?}", free_ports.into_iter().map(|port| port.port).collect::<Vec<_>>());
}

