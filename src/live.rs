//! Instant sync: while RustDo is open it listens to RustDo sharing for each shared list and
//! for "Sync my devices". The service only says "something changed" (a revision number); what
//! changed then comes with a normal, encrypted sync round.
//!
//! Nothing depends on it. Without a connection (a hub of your own, a network that blocks it)
//! RustDo checks every 30 seconds as before; with one it only checks now and then.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use web_time::{Duration, Instant};

/// At most this many connections: any further lists are checked every 30 seconds.
const MAX: usize = 16;

/// What one connection has heard.
#[derive(Default)]
struct Heard {
    /// The newest revision there is.
    rev: AtomicU64,
    /// Listening right now.
    on: AtomicBool,
    /// No longer wanted.
    stop: AtomicBool,
}

struct Line {
    heard: Arc<Heard>,
    /// The newest revision a sync round was started for. A round that fails isn't tried
    /// again because of it: the usual checks take over.
    handled: u64,
    _open: open::Open,
}

#[derive(Default)]
pub struct Live {
    lines: HashMap<String, Line>,
    last_tick: Option<Instant>,
}

/// The address to listen at for a shared list (or an account), at RustDo sharing only.
pub fn address(hub: &str, id: &str, account: bool) -> Option<String> {
    if !crate::sync::is_service(hub) {
        return None;
    }
    let hub = hub.trim_end_matches('/');
    let hub = hub.strip_prefix("https://").map(|h| format!("wss://{h}")).or_else(|| hub.strip_prefix("http://").map(|h| format!("ws://{h}")))?;
    Some(format!("{hub}/api/listen?{}={id}", if account { "key" } else { "code" }))
}

impl Live {
    /// Listens to these addresses, and to no others. Called all the time while RustDo is
    /// showing; connections nobody has looked after for a while close by themselves (a phone
    /// with RustDo in the background).
    pub fn listen(&mut self, wanted: &[String], ctx: &eframe::egui::Context) {
        let now = Instant::now();
        if self.last_tick.is_some_and(|t| now - t < Duration::from_secs(1)) && self.lines.len() == wanted.len().min(MAX) {
            return;
        }
        self.last_tick = Some(now);
        self.lines.retain(|a, line| {
            let keep = wanted.contains(a);
            if !keep {
                line.heard.stop.store(true, Relaxed);
            }
            keep
        });
        for a in wanted.iter().take(MAX) {
            self.lines.entry(a.clone()).or_insert_with(|| {
                let heard = Arc::new(Heard::default());
                Line { handled: 0, _open: open::Open::new(a.clone(), heard.clone(), ctx.clone()), heard }
            });
        }
        for line in self.lines.values() {
            line._open.tick();
        }
    }

    /// Whether there's something new at `address` for a device that has revision `rev`.
    pub fn news(&self, address: &str, rev: u64) -> bool {
        self.lines.get(address).is_some_and(|l| {
            let r = l.heard.rev.load(Relaxed);
            r > rev && r > l.handled
        })
    }

    /// A sync round for `address` starts now.
    pub fn handled(&mut self, address: &str) {
        if let Some(l) = self.lines.get_mut(address) {
            l.handled = l.heard.rev.load(Relaxed);
        }
    }

    /// Whether `address` is being listened to right now.
    pub fn on(&self, address: &str) -> bool {
        self.lines.get(address).is_some_and(|l| l.heard.on.load(Relaxed))
    }
}

/// The revision in the service's message (`{"rev": 12}`).
fn revision(message: &str) -> Option<u64> {
    serde_json::from_str::<serde_json::Value>(message).ok()?.get("rev")?.as_u64()
}

/// How long to wait before connecting again after `failed` tries in a row.
fn pause(failed: u32) -> Duration {
    Duration::from_secs(5 * (1 << failed.min(6)))
}

#[cfg(not(target_arch = "wasm32"))]
mod open {
    use super::{pause, revision, Heard};
    use std::net::{TcpStream, ToSocketAddrs};
    use std::sync::atomic::Ordering::Relaxed;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use tungstenite::{Error, Message};

    /// The line is checked this often (answered by the service without any cost to it).
    const CHECK: Duration = Duration::from_secs(50);
    /// RustDo isn't showing any more: stop until it is.
    const UNATTENDED: Duration = Duration::from_secs(150);

    /// One connection, on its own thread, which sleeps until something comes in.
    pub struct Open {
        thread: std::thread::Thread,
        seen: Arc<Mutex<Instant>>,
        socket: Arc<Mutex<Option<TcpStream>>>,
        heard: Arc<Heard>,
    }

    impl Open {
        pub fn new(address: String, heard: Arc<Heard>, ctx: eframe::egui::Context) -> Self {
            let seen = Arc::new(Mutex::new(Instant::now()));
            let socket = Arc::new(Mutex::new(None));
            let (h, s, k) = (heard.clone(), seen.clone(), socket.clone());
            let thread = std::thread::Builder::new().name("rustdo-live".into()).stack_size(512 * 1024).spawn(move || run(&address, &h, &s, &k, &ctx));
            // No thread to be had: as if nothing could be reached.
            let thread = thread.map(|t| t.thread().clone()).unwrap_or_else(|_| std::thread::current());
            Self { thread, seen, socket, heard }
        }

        /// RustDo is showing.
        pub fn tick(&self) {
            *lock(&self.seen) = Instant::now();
            if !self.heard.on.load(Relaxed) {
                self.thread.unpark();
            }
        }
    }

    impl Drop for Open {
        fn drop(&mut self) {
            self.heard.stop.store(true, Relaxed);
            // Ends the wait for the next message.
            if let Some(s) = lock(&self.socket).take() {
                let _ = s.shutdown(std::net::Shutdown::Both);
            }
            self.thread.unpark();
        }
    }

    fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        m.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn run(address: &str, heard: &Heard, seen: &Mutex<Instant>, socket: &Mutex<Option<TcpStream>>, ctx: &eframe::egui::Context) {
        let unattended = || lock(seen).elapsed() > UNATTENDED;
        let mut failed = 0;
        while !heard.stop.load(Relaxed) {
            if unattended() {
                std::thread::park_timeout(Duration::from_secs(3600));
                continue;
            }
            let started = Instant::now();
            let refused = listen(address, heard, socket, ctx, &unattended).is_err_and(|e| matches!(*e, Error::Http(_)));
            lock(socket).take();
            if heard.on.swap(false, Relaxed) {
                // Back to checking every 30 seconds for now.
                ctx.request_repaint();
            }
            failed = if started.elapsed() > Duration::from_secs(120) { 0 } else { failed + 1 };
            // Refused (a code that was replaced, too many devices): no use asking again soon.
            let until = Instant::now() + if refused { Duration::from_secs(1800) } else { pause(failed) };
            while Instant::now() < until && !heard.stop.load(Relaxed) {
                std::thread::park_timeout(until.saturating_duration_since(Instant::now()));
            }
        }
    }

    fn listen(address: &str, heard: &Heard, keep: &Mutex<Option<TcpStream>>, ctx: &eframe::egui::Context, unattended: &dyn Fn() -> bool) -> Result<(), Box<Error>> {
        let io = |e| Box::new(Error::Io(e));
        let (host, port) = host_port(address);
        let timeout = Duration::from_secs(15);
        let mut last = std::io::Error::from(std::io::ErrorKind::NotFound);
        let mut stream = None;
        for a in (host.as_str(), port).to_socket_addrs().map_err(io)? {
            match TcpStream::connect_timeout(&a, timeout) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(e) => last = e,
            }
        }
        let Some(stream) = stream else { return Err(io(last)) };
        stream.set_read_timeout(Some(timeout)).map_err(io)?;
        stream.set_write_timeout(Some(timeout)).map_err(io)?;
        let tcp = stream.try_clone().map_err(io)?;
        *lock(keep) = stream.try_clone().ok();
        let (mut ws, _) = tungstenite::client_tls(address, stream).map_err(|e| match e {
            tungstenite::HandshakeError::Failure(e) => Box::new(e),
            tungstenite::HandshakeError::Interrupted(_) => Box::new(Error::ConnectionClosed),
        })?;
        tcp.set_read_timeout(Some(CHECK)).map_err(io)?;
        let mut quiet = false;
        loop {
            if heard.stop.load(Relaxed) || unattended() {
                let _ = ws.close(None);
                return Ok(());
            }
            match ws.read() {
                Ok(Message::Text(text)) => {
                    quiet = false;
                    if let Some(rev) = revision(&text) {
                        heard.rev.fetch_max(rev, Relaxed);
                        heard.on.store(true, Relaxed);
                        ctx.request_repaint();
                    }
                }
                Ok(Message::Close(_)) => return Ok(()),
                Ok(_) => quiet = false,
                Err(Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                    // No answer since the last check: the line is dead.
                    if quiet {
                        return Ok(());
                    }
                    quiet = true;
                    ws.send(Message::text("ping")).map_err(Box::new)?;
                }
                Err(e) => return Err(Box::new(e)),
            }
        }
    }

    /// The address's host and port ("wss://hub.rustdo.app/…" → hub.rustdo.app, 443).
    pub fn host_port(address: &str) -> (String, u16) {
        let (port, rest) = match address.strip_prefix("wss://") {
            Some(rest) => (443, rest),
            None => (80, address.trim_start_matches("ws://")),
        };
        let authority = rest.split(['/', '?']).next().unwrap_or("");
        match authority.rsplit_once(':').and_then(|(h, p)| Some((h, p.parse().ok()?))) {
            Some((h, p)) => (h.trim_matches(['[', ']']).to_string(), p),
            None => (authority.to_string(), port),
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod open {
    use super::{pause, revision, Heard};
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::atomic::Ordering::Relaxed;
    use std::sync::Arc;
    use wasm_bindgen::{closure::Closure, JsCast};
    use web_time::Instant;

    /// One connection with the browser's own WebSocket.
    pub struct Open {
        address: String,
        heard: Arc<Heard>,
        ctx: eframe::egui::Context,
        now: Rc<RefCell<Now>>,
    }

    #[derive(Default)]
    struct Now {
        socket: Option<web_sys::WebSocket>,
        failed: u32,
        /// Not connected: when to try again.
        again: Option<Instant>,
        checked: Option<Instant>,
        // Kept for as long as the socket.
        _message: Option<Closure<dyn FnMut(web_sys::MessageEvent)>>,
        _closed: Option<Closure<dyn FnMut()>>,
    }

    impl Open {
        pub fn new(address: String, heard: Arc<Heard>, ctx: eframe::egui::Context) -> Self {
            let open = Self { address, heard, ctx, now: Default::default() };
            open.connect();
            open
        }

        /// Called all the time while the page is showing: connects again, and keeps the line.
        pub fn tick(&self) {
            let again = self.now.borrow().again;
            if again.is_some_and(|t| Instant::now() >= t) {
                self.connect();
            }
            let mut now = self.now.borrow_mut();
            if self.heard.on.load(Relaxed) && now.checked.is_none_or(|t| t.elapsed().as_secs() >= 50) {
                now.checked = Some(Instant::now());
                if let Some(s) = &now.socket {
                    let _ = s.send_with_str("ping");
                }
            }
        }

        fn connect(&self) {
            let Ok(socket) = web_sys::WebSocket::new(&self.address) else {
                self.now.borrow_mut().again = None;
                return;
            };
            let (heard, ctx, now) = (self.heard.clone(), self.ctx.clone(), Rc::downgrade(&self.now));
            let message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
                if let Some(rev) = e.data().as_string().and_then(|t| revision(&t)) {
                    heard.rev.fetch_max(rev, Relaxed);
                    heard.on.store(true, Relaxed);
                    if let Some(now) = now.upgrade() {
                        now.borrow_mut().failed = 0;
                    }
                    ctx.request_repaint();
                }
            });
            let (heard, ctx, now) = (self.heard.clone(), self.ctx.clone(), Rc::downgrade(&self.now));
            let closed = Closure::<dyn FnMut()>::new(move || {
                heard.on.store(false, Relaxed);
                if let Some(now) = now.upgrade() {
                    let mut now = now.borrow_mut();
                    now.failed += 1;
                    now.again = Some(Instant::now() + pause(now.failed));
                }
                ctx.request_repaint();
            });
            socket.set_onmessage(Some(message.as_ref().unchecked_ref()));
            socket.set_onclose(Some(closed.as_ref().unchecked_ref()));
            let mut now = self.now.borrow_mut();
            now.again = None;
            now.socket = Some(socket);
            now._message = Some(message);
            now._closed = Some(closed);
        }
    }

    impl Drop for Open {
        fn drop(&mut self) {
            if let Some(s) = self.now.borrow_mut().socket.take() {
                s.set_onmessage(None);
                s.set_onclose(None);
                let _ = s.close();
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let a = address("https://hub.rustdo.app/", "AB12", false).unwrap();
        assert_eq!(a, "wss://hub.rustdo.app/api/listen?code=AB12");
        assert_eq!(address("https://hub.rustdo.app", "AB12", true).unwrap(), "wss://hub.rustdo.app/api/listen?key=AB12");
        // A hub of your own doesn't have this.
        assert_eq!(address("http://192.168.1.20:7979", "AB12", false), None);
        assert_eq!(open::host_port(&a), ("hub.rustdo.app".to_string(), 443));
        assert_eq!(open::host_port("ws://localhost:8787/api/listen"), ("localhost".to_string(), 8787));
    }

    #[test]
    fn hears_revisions_and_reconnects() {
        // A tiny service: says where things stand, then a change, then hangs up.
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("ws://{}/api/listen?code=X", server.local_addr().unwrap());
        let (go, wait) = std::sync::mpsc::channel::<()>();
        let served = std::thread::spawn(move || {
            let (s, _) = server.accept().unwrap();
            let mut ws = tungstenite::accept(s).unwrap();
            ws.send(tungstenite::Message::text(r#"{"rev":3}"#)).unwrap();
            wait.recv().unwrap();
            ws.send(tungstenite::Message::text(r#"{"rev":4}"#)).unwrap();
            // Until the app stops listening.
            while ws.read().is_ok() {}
        });
        let ctx = eframe::egui::Context::default();
        let mut live = Live::default();
        let until = |live: &Live, rev: u64, on: bool| {
            for _ in 0..200 {
                if live.news(&at, rev) == on && live.on(&at) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            false
        };
        live.listen(std::slice::from_ref(&at), &ctx);
        assert!(until(&live, 2, true));
        assert!(!live.news(&at, 3), "this device has that already");
        live.handled(&at);
        assert!(!live.news(&at, 2), "a round is under way for it");
        go.send(()).unwrap();
        assert!(until(&live, 3, true), "the next change is news again");
        live.listen(&[], &ctx);
        assert!(!live.on(&at));
        served.join().unwrap();
        assert_eq!((pause(1), pause(50)), (Duration::from_secs(10), Duration::from_secs(320)));
    }
}
