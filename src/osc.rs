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

    pub fn try_set_chatbox(&self, text: String) -> io::Result<()> {
        let msg_buf = encoder::encode(&OscPacket::Message(OscMessage {
            addr: "/chatbox/input".to_string(),
            args: vec![
                OscType::String(text), // text
                OscType::Bool(true),   // send immediately
                OscType::Bool(false),  // play notification
            ],
        }))
        .unwrap();
        if let Some(addr) = self.vrc_addr.read().unwrap().as_ref() {
            self.sock.send_to(&msg_buf, addr)?;
        }
        Ok(())
    }

    pub fn set_chatbox(&self, text: String) {
        match self.try_set_chatbox(text) {
            Ok(_) => {}
            Err(err) => warn!("Error sending OSC message: {:?}", err),
        }
    }
}
