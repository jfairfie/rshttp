use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    println!("Starting the Server");

    let port = "8080";
    let ip = "127.0.0.1";

    println!("Server started on {}:{}", ip, port);

    let address = format!("{}:{}", ip, port);

    let listener =  match TcpListener::bind(&address).await {
        Ok(listener) => listener,
        Err(e) => panic!("Failed to bind to {}:{}: {}", ip, port, e)
    };

    loop {
        match listener.accept().await {
            Ok((mut socket, _)) => {
                let mut buffer = [0; 1024];

                match socket.read(&mut buffer).await {
                    Ok(n) if n == 0 => return, // Closing the connection
                    Ok(n) => {
                        // Received a request
                        let request = String::from_utf8_lossy(&buffer[..n]);

                        println!("Received: {}", request);

                        let response = "HTTP/1.1 200 OK\r\n\
                                             Content-Type: text/plain\r\n\
                                             Content-Length: 13\r\n\
                                             \r\n\
                                             Hello World!";

                        if let Err(e) = socket.write_all(response.as_bytes()).await {
                            println!("Error writing response: {}", e);
                        }
                    },
                    Err(e) => eprintln!("Error: {}", e),
                }
            },
            Err(e) => eprintln!("Error accepting connection: {}", e),
        }
    }
}
