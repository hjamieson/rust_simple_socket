use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
};

use simple_socket::parse_nums;

fn main() -> std::io::Result<()> {
    let server = TcpStream::connect("localhost:8080")?;
    let mut socket = &server;

    let mut response = String::new();
    let mut rdr = BufReader::new(&server);
    let stdin = io::stdin();
    let mut input = String::new();

    rdr.read_line(&mut response)?;
    println!("srvr: {}", response);

    loop {
        response.clear();
        rdr.read_line(&mut response)?;
        println!("srvr: {}", response);
        input.clear();
        stdin.read_line(&mut input)?;

        if input.trim().len() == 0 {
            break;
        }

        if let Ok(_) = parse_nums(&input) {
            //eprintln!("nums: {nums:?}");
            let _ = write!(socket, "{input}");
            response.clear();
            let _ = rdr.read_line(&mut response)?;
            println!("srvr: {response}");
        }
    }
    Ok(())
}
