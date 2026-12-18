use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::PathBuf,
    sync::Arc,
};

pub struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
}

pub struct Response {
    status_code: u16,
    status_text: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

pub struct Server {}

impl Response {
    pub fn new(status_code: u16, status_text: &str) -> Self {
        Response {
            status_code,
            status_text: status_text.to_string(),
            headers: HashMap::new(),
            body: Vec::new(),
        }
    }

    pub fn with_body(mut self, body: Vec<u8>, content_type: &str) -> Self {
        self.headers
            .insert("Content-Type".to_string(), content_type.to_string());
        self.headers
            .insert("Content-Length".to_string(), body.len().to_string());
        self.body = body;
        self
    }

    pub fn with_body_text(mut self, body: String) -> Self {
        self.headers.insert(
            "Content-Type".to_string(),
            "text/plain; charset=utf-8".to_string(),
        );
        self.headers
            .insert("Content-Length".to_string(), body.len().to_string());
        self.body = body.into_bytes();
        self
    }

    pub fn into_bytes(&self) -> Vec<u8> {
        let mut response = format!("HTTP/1.1 {} {}\r\n", self.status_code, self.status_text);
        for (k, v) in &self.headers {
            response.push_str(&format!("{} {}\r\n", k, v));
        }
        response.push_str("Connection: close\r\n");
        response.push_str("\r\n");
        let mut bytes = response.into_bytes();
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

impl Request {
    pub fn parse_request(data: &[u8]) -> Option<Request> {
        let text = std::str::from_utf8(data).ok()?;
        let mut lines = text.lines();

        // Parse request line: METHOD PATH HTTP/1.1
        let request_line = lines.next()?;
        let mut parts = request_line.split_whitespace();
        let method = parts.next()?.to_string();
        let path = parts.next()?.to_string();
        let _version = parts.next()?;

        // Parse headers
        let mut headers = HashMap::new();
        for line in &mut lines {
            if line.is_empty() {
                break; // end of headers
            }
            if let Some((key, value)) = line.split_once(':') {
                headers.insert(key.trim().to_lowercase(), value.trim().to_string());
            }
        }

        Some(Request {
            method,
            path,
            headers,
        })
    }
}

impl Server {
    fn guess_content_type(path: &str) -> &str {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        match ext {
            "html" | "htm" => "text/html; charset=utf-8",
            "css" => "text/css; charset=utf-8",
            "js" => "application/javascript; charset=utf-8",
            "json" => "application/json",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "svg" => "image/svg+xml",
            "ico" => "image/x-icon",
            "txt" => "text/plain; charset=utf-8",
            "pdf" => "application/pdf",
            "xml" => "application/xml; charset=utf-8",
            "zip" => "application/zip",
            "woff" => "font/woff",
            "woff2" => "font/woff2",
            "ttf" => "font/ttf",
            "mp3" => "audio/mpeg",
            "mp4" => "video/mp4",
            "wasm" => "application/wasm",
            _ => "application/octet-stream",
        }
    }

    fn validate_path(raw_path: &str) -> Option<String> {
        let path = raw_path.trim_start_matches('/');

        // Reject paths with ".." to prevent directory traversal
        if path.contains("..") {
            return None;
        }

        // Default to index.html for directory requests
        if path.is_empty() || path.ends_with('/') {
            Some(format!("{}index.html", path))
        } else {
            Some(path.to_string())
        }
    }

    fn serve_file(path: &str, serve_dir: &PathBuf, head_only: bool) -> Response {
        println!("Serving {:?} {:?}", path, serve_dir);
        let validated_path = match Self::validate_path(path) {
            Some(p) => p,
            None => {
                let resp = Response::new(400, "Bad Request");
                return resp.with_body_text("400 Bad Request: Invalid path".to_string());
            }
        };

        let file_path = serve_dir.join(&validated_path);
        println!("file_path {:?}", file_path);

        // Canonicalize the path and verify it stays within serve_dir
        let canonical = match file_path.canonicalize() {
            Ok(p) => p,
            Err(_) => {
                let resp = Response::new(404, "Not Found");
                return resp.with_body_text("404 Not Found".to_string());
            }
        };

        let serve_dir_canonical = match serve_dir.canonicalize() {
            Ok(p) => p,
            Err(_) => {
                let resp = Response::new(500, "Internal Server Error");
                return resp.with_body_text("500 Internal Server Error".to_string());
            }
        };

        if !canonical.starts_with(&serve_dir_canonical) {
            let resp = Response::new(403, "Forbidden");
            return resp.with_body_text("403 Forbidden".to_string());
        }

        let content_type = Self::guess_content_type(&validated_path);

        if head_only {
            // For HEAD, we only need metadata, not the body
            let metadata = match fs::metadata(&canonical) {
                Ok(m) => m,
                Err(_) => {
                    let resp = Response::new(404, "Not Found");
                    return resp.with_body_text("404 Not Found".to_string());
                }
            };

            let mut resp = Response::new(200, "OK");
            resp.headers
                .insert("Content-Length".to_string(), metadata.len().to_string());
            resp.headers
                .insert("Content-Type".to_string(), content_type.to_string());
            return resp;
        }

        // For GET, read the file
        let mut file = match fs::File::open(&canonical) {
            Ok(f) => f,
            Err(_) => {
                let resp = Response::new(404, "Not Found");
                return resp.with_body_text("404 Not Found".to_string());
            }
        };

        let mut body = Vec::new();
        if let Err(_) = file.read_to_end(&mut body) {
            let resp = Response::new(500, "Internal Server Error");
            return resp.with_body_text("500 Internal Server Error".to_string());
        }

        Response::new(200, "OK").with_body(body, content_type)
    }

    pub fn handle_connection(mut socket: TcpStream, serve_dir: Arc<PathBuf>) {
        let buf_reader = BufReader::new(&socket);
        let http_request: Vec<_> = buf_reader
            .lines()
            .map(|result| result.unwrap())
            .take_while(|line| !line.is_empty())
            .collect();

        println!("Request: {http_request:#?}");
        let binding = http_request.join("\r\n");

        // Parse the request
        let request = match Request::parse_request(binding.as_bytes()) {
            Some(req) => req,
            None => {
                let response = Response::new(400, "Bad Request")
                    .with_body_text("400 Bad Request: Unable to parse request".to_string());
                let _ = socket.write_all(&response.into_bytes());
                return;
            }
        };

        println!(
            "{} {} {} -> {}",
            request.method,
            request.path,
            request
                .headers
                .get("host")
                .map(|h| h.as_str())
                .unwrap_or("-"),
            socket.local_addr().unwrap()
        );

        // Route the request
        let response = match request.method.as_str() {
            "GET" => Self::serve_file(&request.path, &serve_dir, false),
            "HEAD" => Self::serve_file(&request.path, &serve_dir, true),
            _ => {
                let mut resp = Response::new(405, "Method Not Allowed");
                resp.headers
                    .insert("Allow".to_string(), "GET, HEAD".to_string());
                resp.with_body_text("405 Method Not Allowed".to_string())
            }
        };

        // Send the response
        let _ = socket.write_all(&response.into_bytes());
    }
}
