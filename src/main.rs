use libc::{
    AF_INET, INADDR_ANY, SOCK_STREAM, accept, bind, close, listen, read, sockaddr, sockaddr_in,
    socket, write,
};
use matchit::Router;
use std::mem;
use std::str::from_utf8;

#[derive(Debug)]
struct HttpRequest<'a> {
    method: &'a str,
    path: &'a str,
    headers_raw: &'a str,
    body: &'a [u8],
}

#[derive(Debug)]
struct Request {
    path: String,
}
#[derive(Debug)]
struct Response {
    body: String,
}

type HandlerFn = fn(&Request) -> Response;

enum StatusCode {
    OK = 200,
    PNF = 404,
    MNA = 405,
}

struct RouteHandler {
    get_router: Router<HandlerFn>,
    post_router: Router<HandlerFn>,
}

impl RouteHandler {
    fn new() -> Self {
        Self {
            get_router: Router::new(),
            post_router: Router::new(),
        }
    }
}

fn main() {
    let mut route_handler = RouteHandler::new();

    route_handler
        .get_router
        .insert("/helloworld", hello_world)
        .expect("Failed to insert route");

    route_handler
        .post_router
        .insert("/postworld", post_world)
        .expect("Failed to insert route");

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
                &mut client_addr as *mut sockaddr_in as *mut sockaddr,
                &mut client_len,
            );

            if client_fd < 0 {
                eprintln!("Failed to accept connection");
                continue;
            }

            println!("Connection accepted {}", client_fd);

            handle_client(client_fd, &route_handler);
        }
    }
}

unsafe fn handle_client(client_fd: i32, route_handler: &RouteHandler) {
    unsafe {
        let mut buffer = [0u8; 1024];

        let bytes_read = read(
            client_fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            buffer.len(),
        );

        if bytes_read > 0 {
            let request = parse_zero_copy(&buffer);

            if request.is_none() {
                return;
            }

            let request = request.unwrap();

            let body = String::from_utf8_lossy(request.body);

            println!("Received: {}, Path: {}", request.method, request.path);
            println!("Body:: {}", body);

            let matched;

            // Check for the route
            match request.method {
                "GET" => matched = route_handler.get_router.at(request.path),
                "POST" => matched = route_handler.post_router.at(request.path),
                _ => {
                    respond("Invalid Method", StatusCode::MNA, client_fd);
                    return;
                }
            }

            match matched {
                Ok(path) => {
                    println!("Route found");
                    let req = Request {
                        path: request.path.to_string(),
                    };
                    let handler = path.value;

                    let resp = handler(&req);
                    respond(&resp.body, StatusCode::OK, client_fd);
                }
                Err(err) => {
                    eprintln!("No route found for {}", err);
                    respond("Not Found", StatusCode::PNF, client_fd);
                }
            }
        }

        close(client_fd);
    }
}

unsafe fn respond(response: &str, status_code: StatusCode, client_fd: i32) {
    unsafe {
        let response = format!("HTTP/1.1 {} OK\r\n\r\n{}", status_code as i32, response);

        write(
            client_fd,
            response.as_ptr() as *mut libc::c_void,
            response.len(),
        );
    }
}

fn parse_zero_copy(buffer: &[u8]) -> Option<HttpRequest> {
    let str_buf = from_utf8(buffer).ok()?;

    let (header, body) = str_buf.split_once("\r\n\r\n")?;
    let (request_line, headers_rest) = header.split_once("\r\n")?;

    let mut parts = request_line.split_whitespace();
    let method = parts.next()?;
    let path = parts.next()?;

    Some(HttpRequest {
        method,
        path,
        headers_raw: headers_rest,
        body: body.as_bytes(),
    })
}

fn hello_world(request: &Request) -> Response {
    Response {
        body: "Hello World this is new!".to_string(),
    }
}

fn post_world(request: &Request) -> Response {
    Response {
        body: "This is a post hello world".to_string(),
    }
}
