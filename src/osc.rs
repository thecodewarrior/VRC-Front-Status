use log::warn;
use rosc::{OscMessage, OscPacket, OscType, encoder};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct VrcOscSender {
    vrc_addr: Arc<RwLock<Option<SocketAddr>>>,
    sock: Arc<UdpSocket>,
}

impl VrcOscSender {
    pub fn new() -> io::Result<VrcOscSender> {
        let sock = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0))?;
        sock.set_nonblocking(true)?;

        Ok(VrcOscSender {
            vrc_addr: Arc::new(RwLock::new(Some(
                SocketAddrV4::new(Ipv4Addr::LOCALHOST, 9000).into(),
            ))),
            sock: Arc::new(sock),
        })
    }

    pub fn set_localhost_port(&self, port: u16) {
        self.set_addr(Some(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port).into()));
    }

    pub fn set_addr(&self, addr: Option<SocketAddr>) {
        if let Ok(mut addr_ref) = self.vrc_addr.write() {
            *addr_ref = addr;
        }
    }

    pub fn set_chatbox(&self, text: String) {
        self.send_message(
            "/chatbox/input".to_string(),
            vec![
                OscType::String(text), // text
                OscType::Bool(true),   // send immediately
                OscType::Bool(false),  // play notification
            ],
        )
    }

    pub fn set_parameter(&self, parameter: String, value: i32) {
        self.send_message(
            format!("/avatar/parameters/{}", parameter),
            vec![OscType::Int(value)],
        )
    }

    fn send_message(&self, addr: String, args: Vec<OscType>) {
        let msg_buf = encoder::encode(&OscPacket::Message(OscMessage { addr, args })).unwrap();
        if let Some(addr) = self.vrc_addr.read().unwrap().as_ref() {
            match self.sock.send_to(&msg_buf, addr) {
                Ok(_) => {}
                Err(err) => warn!("Error sending OSC message: {:?}", err),
            }
        }
    }
}
