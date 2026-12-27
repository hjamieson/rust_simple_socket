use simple_socket::parse_input_and_sum;
#[allow(unused)]
use std::io::Write;
use std::{
    io::{BufRead, BufReader, BufWriter},
    net::{TcpListener, TcpStream},
};

const ADDR: &str = "localhost:8080";

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind(ADDR)?;
    println!("listener ok");
    for stream in listener.incoming() {
        handle_client(stream?)?;
    }
    Ok(())
}

fn handle_client(stream: TcpStream) -> std::io::Result<()> {
    let mut rdr: std::io::BufReader<_> = BufReader::new(&stream);
    let mut out = BufWriter::new(&stream);
    let _ = write!(out, "helo from server!\n");
    out.flush()?;

    loop {
        write!(out, "input> \n")?;
        out.flush()?;
        let mut line = String::new();
        match rdr.read_line(&mut line) {
            Ok(0) => {
                eprintln!("client disconnected");
                return Ok(());
            }
            Ok(_) => {
                let result = parse_input_and_sum(&line);
                let _ = match result {
                    Ok(n) => write!(out, "{n}\n"),
                    Err(e) => {
                        eprintln!("bad input: {:?}", e);
                        write!(out, "{}\n", e)
                    }
                };
                out.flush()?;
            }
            Err(e) => eprintln!("read failure: {e}"),
        }
    }
}
