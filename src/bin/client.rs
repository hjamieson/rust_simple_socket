use std::{
    io::{self, BufRead, BufReader, Write},
    net::TcpStream,
};


fn main() -> std::io::Result<()> {
    let server = TcpStream::connect("localhost:8080")?;

    let mut response = String::new();
    let mut rdr = BufReader::new(&server);
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut input = String::new();

    rdr.read_line(&mut response)?;
    (&stdout).write_all(format!("srvr: {}", response).as_bytes())?;

    loop {
        response.clear();
        rdr.read_line(&mut response)?;
        (&stdout).write_all(format!("srvr: {}", response.trim()).as_bytes())?;
        (&stdout).flush()?;
        input.clear();
        stdin.read_line(&mut input)?;

        if input.trim().len() == 0 {
            break;
        }

            (&server).write_all(input.as_bytes())?;
            response.clear();
            rdr.read_line(&mut response)?;
            (&stdout).write_all(format!("srvr: {response}").as_bytes())?;
            (&stdout).flush()?;
    }
    Ok(())
}
