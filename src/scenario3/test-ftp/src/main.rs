use std::io::Write;
use std::net::TcpStream;

fn main() {
    let address = "127.0.0.1:5000";

    match TcpStream::connect(address) {
        Ok(mut stream) => {
            println!("Connected to server!");

            let message = "Hello from Rust!\n";
            stream.write_all(message.as_bytes()).unwrap();
        }
        Err(e) => {
            println!("Failed to connect: {}", e);
        }
    }
}