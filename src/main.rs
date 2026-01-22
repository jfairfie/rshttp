use libc::{AF_INET, INADDR_ANY, SOCK_STREAM, accept, bind, close, listen, read, sockaddr, sockaddr_in, socket, write};
use std::mem;

fn main() {
    unsafe {
        // Creating the socket
        let server_fd = socket(AF_INET, SOCK_STREAM, 0);

        if server_fd < 0 {
            panic!("Failed to create socket");
        }

        println!("Socket created");

        // Assign the address 127.0.0.1 and port 4221
        let mut address: sockaddr_in = mem::zeroed();

        address.sin_family = AF_INET as u8;
        address.sin_port = 4221u16.to_be();
        address.sin_addr.s_addr = INADDR_ANY.to_be();

        let address_ptr: *const sockaddr = &address as *const sockaddr_in as *const libc::sockaddr;
        let address_len: u32 = size_of::<sockaddr_in>() as u32;

        let bind_res = bind(server_fd, address_ptr, address_len);

        if bind_res < 0 {
            panic!("Failed to bind socket");
        }

        println!("Socket bound");

        let listen_res = listen(server_fd, 10);

        if listen_res < 0 {
            panic!("Failed to listen on socket");
        }

        loop {
            println!("Waiting for a connection...");

            let mut client_addr: sockaddr_in = mem::zeroed();
            let mut client_len = mem::size_of::<sockaddr_in>() as u32;

            let client_fd = accept(
                server_fd,
                &mut client_addr as *mut sockaddr_in as *mut libc::sockaddr,
                &mut client_len,
            );

            if client_fd < 0 {
                eprintln!("Failed to accept connection");
                continue;
            }

            println!("Connection accepted {}", client_fd);

            handle_client(client_fd);
        }
    }
}

unsafe fn handle_client(client_fd: i32) {
    unsafe {
        let mut buffer = [0u8; 1024];

        let bytes_read = read(
            client_fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            buffer.len(),
        );

        if bytes_read > 0 {
            let request = String::from_utf8_lossy(&buffer[..bytes_read as usize]);
            println!("Received: {}", request);

            let response = "HTTP/1.1 200 OK\r\n\r\nHello World!";

            write(client_fd, response.as_ptr() as *mut libc::c_void, response.len());
        }

        close(client_fd);
    }
}
