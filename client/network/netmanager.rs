use std::{net::{SocketAddr, SocketAddrV4, UdpSocket}, time::SystemTime};

use postcard::{to_allocvec};
use renet::{ConnectionConfig, RenetClient};
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};
use shared::message::ClientToServerMessage;

pub struct ClientNetworkManager {
    client: RenetClient
}

#[derive(Clone, Copy, Debug)]
pub enum ClientNetworkConnectionError {
    InvalidAddress,
    UnableToConnect
}

impl ClientNetworkManager {
    pub fn new() -> Self {
        Self {
            client: RenetClient::new(ConnectionConfig::default())
        }
    }

    pub fn attempt_register_server<S: Into<String>>(&mut self, addr: &str, username: S, password: S) -> Result<(), ClientNetworkConnectionError> {
        let auth = ClientAuthentication::Unsecure {
            server_addr: addr.parse().map_err(|_| ClientNetworkConnectionError::InvalidAddress)?,
            protocol_id: 0,
            client_id: 0,
            user_data: None
        };

        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();

        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();

        let mut transport = NetcodeClientTransport::new(now, auth, socket).map_err(|_| ClientNetworkConnectionError::UnableToConnect)?;

        let data = to_allocvec(&ClientToServerMessage::RegisterAccount { 
            username: username.into(),
            password: password.into()
        }).unwrap();

        

        Ok(())
    }

    pub fn attempt_login_server<S: Into<String>>(&mut self, addr: &str, username: S, password: S) -> Option<()> {
        let (server, _) = self.handler.network().connect(Transport::FramedTcp, addr).ok()?;

        let data = to_allocvec(&ClientToServerMessage::RegisterAccount { 
            username: username.into(),
            password: password.into()
        }).unwrap();

        self.handler.network().send(server, &data);

        Some(())
    }

    pub fn read(&mut self) {
        while let Some(res) = self.receiver.try_receive() {
            if let StoredNodeEvent::Network(e) = res {
                match e {
                    StoredNetEvent::Message(endpont, data) => {
                        let data = 
                    },
                    _ => {

                    }
                }
            }
        }
    }
}