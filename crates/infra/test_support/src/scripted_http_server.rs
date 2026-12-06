use std::{
    collections::{BTreeMap, VecDeque},
    io::Result as IoResult,
    net::SocketAddr,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    spawn,
    task::JoinHandle,
};

const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";
const HEADER_TERMINATOR: &[u8] = b"\r\n\r\n";
const CONTENT_LENGTH_HEADER: &str = "content-length";
const READ_BUFFER_SIZE: usize = 8192;
const UNSCRIPTED_STATUS: u16 = 501;
const WILDCARD: char = '*';
const WILDCARD_STOPS: [char; 2] = ['/', '?'];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceivedRequest {
    pub method: String,
    pub path: String,
    pub body: String,
}

#[derive(Debug, Clone)]
struct ScriptedResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

#[derive(Debug)]
struct BodyMatchedResponses {
    request_line: String,
    body_fragment: String,
    responses: VecDeque<ScriptedResponse>,
}

#[derive(Debug, Default)]
struct ServerState {
    scripted_responses: BTreeMap<String, VecDeque<ScriptedResponse>>,
    body_matched_responses: Vec<BodyMatchedResponses>,
    requests_received: Vec<ReceivedRequest>,
    headers_received: Vec<Vec<(String, String)>>,
}

#[derive(Debug)]
pub struct ScriptedHttpServer {
    address: SocketAddr,
    state: Arc<Mutex<ServerState>>,
    accept_task: JoinHandle<()>,
}

impl ScriptedHttpServer {
    pub async fn start() -> IoResult<Self> {
        let listener = TcpListener::bind(LOOPBACK_ADDRESS).await?;
        let address = listener.local_addr()?;
        let state = Arc::new(Mutex::new(ServerState::default()));
        let accept_task = spawn(accept_connections(listener, Arc::clone(&state)));
        Ok(Self {
            address,
            state,
            accept_task,
        })
    }

    pub fn get_url(&self) -> String {
        format!("http://{}", self.address)
    }

    pub fn respond(&self, request_line: &str, status: u16, body: &str) {
        self.script(request_line, status, Vec::new(), body);
    }

    pub fn respond_with_header(
        &self,
        request_line: &str,
        status: u16,
        header: (&str, &str),
        body: &str,
    ) {
        let (name, value) = header;
        self.script(
            request_line,
            status,
            vec![(name.to_string(), value.to_string())],
            body,
        );
    }

    pub fn respond_when_body_contains(
        &self,
        request_line: &str,
        body_fragment: &str,
        status: u16,
        body: &str,
    ) {
        let response = ScriptedResponse {
            status,
            headers: Vec::new(),
            body: body.to_string(),
        };
        let mut guard = lock(&self.state);
        let existing = guard.body_matched_responses.iter_mut().find(|scripted| {
            scripted.request_line == request_line && scripted.body_fragment == body_fragment
        });
        match existing {
            Some(scripted) => scripted.responses.push_back(response),
            None => guard.body_matched_responses.push(BodyMatchedResponses {
                request_line: request_line.to_string(),
                body_fragment: body_fragment.to_string(),
                responses: VecDeque::from([response]),
            }),
        }
    }

    pub fn requests_received(&self) -> Vec<ReceivedRequest> {
        lock(&self.state).requests_received.clone()
    }

    pub fn requests_received_with_body_containing(
        &self,
        body_fragment: &str,
    ) -> Vec<ReceivedRequest> {
        lock(&self.state)
            .requests_received
            .iter()
            .filter(|request| request.body.contains(body_fragment))
            .cloned()
            .collect()
    }

    pub fn requests_received_with_method(&self, method: &str) -> Vec<ReceivedRequest> {
        lock(&self.state)
            .requests_received
            .iter()
            .filter(|request| request.method == method)
            .cloned()
            .collect()
    }

    pub fn header_values_received(&self, header_name: &str) -> Vec<String> {
        lock(&self.state)
            .headers_received
            .iter()
            .flatten()
            .filter(|(name, _)| name.eq_ignore_ascii_case(header_name))
            .map(|(_, value)| value.clone())
            .collect()
    }

    fn script(&self, request_line: &str, status: u16, headers: Vec<(String, String)>, body: &str) {
        lock(&self.state)
            .scripted_responses
            .entry(request_line.to_string())
            .or_default()
            .push_back(ScriptedResponse {
                status,
                headers,
                body: body.to_string(),
            });
    }
}

impl Drop for ScriptedHttpServer {
    fn drop(&mut self) {
        self.accept_task.abort();
    }
}

async fn accept_connections(listener: TcpListener, state: Arc<Mutex<ServerState>>) {
    while let Ok((stream, _peer_address)) = listener.accept().await {
        spawn(serve_connection(stream, Arc::clone(&state)));
    }
}

async fn serve_connection(mut stream: TcpStream, state: Arc<Mutex<ServerState>>) {
    let Some((request, headers)) = read_request(&mut stream).await else {
        return;
    };
    let response = take_response(&state, request, headers);
    let extra_headers = response
        .headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect::<Vec<String>>()
        .concat();
    let message = format!(
        "HTTP/1.1 {} Scripted\r\ncontent-type: application/json\r\n{extra_headers}content-length: {}\r\nconnection: close\r\n\r\n{}",
        response.status,
        response.body.len(),
        response.body
    );
    if stream.write_all(message.as_bytes()).await.is_ok() {
        drop(stream.shutdown().await);
    }
}

async fn read_request(stream: &mut TcpStream) -> Option<(ReceivedRequest, Vec<(String, String)>)> {
    let mut received = Vec::new();
    let header_length = loop {
        if let Some(position) = find_header_end(&received) {
            break position;
        }
        read_more(stream, &mut received).await?;
    };
    let (head_bytes, body_start) = received.split_at_checked(header_length)?;
    let head = String::from_utf8_lossy(head_bytes).into_owned();
    let mut body = body_start.to_vec();
    let content_length = parse_content_length(&head);
    while body.len() < content_length {
        read_more(stream, &mut body).await?;
    }

    let mut request_line = head.lines().next()?.split_whitespace();
    let request = ReceivedRequest {
        method: request_line.next()?.to_string(),
        path: request_line.next()?.to_string(),
        body: String::from_utf8_lossy(&body).into_owned(),
    };
    Some((request, parse_headers(&head)))
}

async fn read_more(stream: &mut TcpStream, received: &mut Vec<u8>) -> Option<()> {
    let mut chunk = [0_u8; READ_BUFFER_SIZE];
    let read_count = stream.read(&mut chunk).await.ok()?;
    if read_count == 0 {
        return None;
    }
    received.extend_from_slice(chunk.get(..read_count)?);
    Some(())
}

fn find_header_end(received: &[u8]) -> Option<usize> {
    received
        .windows(HEADER_TERMINATOR.len())
        .position(|window| window == HEADER_TERMINATOR)
        .map(|position| position + HEADER_TERMINATOR.len())
}

fn parse_headers(head: &str) -> Vec<(String, String)> {
    head.lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .collect()
}

fn parse_content_length(head: &str) -> usize {
    head.lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case(CONTENT_LENGTH_HEADER))
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0)
}

fn take_response(
    state: &Mutex<ServerState>,
    request: ReceivedRequest,
    headers: Vec<(String, String)>,
) -> ScriptedResponse {
    let request_line = format!("{} {}", request.method, request.path);
    let mut guard = lock(state);
    let body_matched = guard
        .body_matched_responses
        .iter_mut()
        .find(|scripted| {
            scripted.request_line == request_line && request.body.contains(&scripted.body_fragment)
        })
        .and_then(|scripted| take_next_response(&mut scripted.responses));
    let scripted = body_matched
        .or_else(|| {
            guard
                .scripted_responses
                .get_mut(&request_line)
                .and_then(take_next_response)
        })
        .or_else(|| {
            guard
                .scripted_responses
                .iter_mut()
                .find(|(pattern, _)| {
                    pattern.contains(WILDCARD) && matches_pattern(pattern, &request_line)
                })
                .and_then(|(_, responses)| take_next_response(responses))
        });
    guard.requests_received.push(request);
    guard.headers_received.push(headers);
    drop(guard);
    scripted.unwrap_or_else(|| ScriptedResponse {
        status: UNSCRIPTED_STATUS,
        headers: Vec::new(),
        body: format!("no scripted response for {request_line}"),
    })
}

fn matches_pattern(pattern: &str, request_line: &str) -> bool {
    let Some((literal, rest_of_pattern)) = pattern.split_once(WILDCARD) else {
        return pattern == request_line;
    };
    let Some(after_literal) = request_line.strip_prefix(literal) else {
        return false;
    };
    let wildcard_reach = after_literal
        .find(WILDCARD_STOPS)
        .unwrap_or(after_literal.len());
    (0..=wildcard_reach)
        .filter_map(|consumed| after_literal.get(consumed..))
        .any(|remainder| matches_pattern(rest_of_pattern, remainder))
}

fn take_next_response(responses: &mut VecDeque<ScriptedResponse>) -> Option<ScriptedResponse> {
    if responses.len() > 1 {
        responses.pop_front()
    } else {
        responses.front().cloned()
    }
}

fn lock(state: &Mutex<ServerState>) -> MutexGuard<'_, ServerState> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
