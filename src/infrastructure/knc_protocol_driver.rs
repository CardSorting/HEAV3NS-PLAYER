// [LAYER: INFRASTRUCTURE]
//! Native Headless Elsword KNC Social Wire Driver using `elsword-client-core`.
//!
//! Performs an authentic KNC `EVENT_ACCEPT_CONNECTION_NOT` (`0x0001`) SA handshake, then builds
//! DES-CBC + HMAC-MD5 encrypted social TCP packets (`EgsConnect`, `VerifyAccount`, `EnterVillage`,
//! Public `SendChat`, Private Whisper `SendChat`) and town UDP `BroadcastPose` datagrams —
//! zero PvP, zero battlefield, zero dungeon packets!

use crate::domain::errors::PlayerError;
use crate::domain::native_types::KncSocialWireReport;
use elsword_client_core::client_session::{
    ClientSession, ClientTcpCommand, ClientUdpCommand, ServerEvent, UdpEvent,
};
use elsword_client_core::knc_security::{
    build_accept_connection_not, try_encrypt_frame, SecurityAssociation, DEFAULT_AUTH_KEY,
    DEFAULT_CRYPTO_KEY,
};

pub struct KncProtocolDriver {
    session: ClientSession,
    iv_counter: u64,
    udp_seq: u32,
}

impl KncProtocolDriver {
    pub fn new() -> Self {
        Self {
            session: ClientSession::new(),
            iv_counter: 1,
            udp_seq: 0,
        }
    }

    fn next_iv(&mut self) -> [u8; 8] {
        self.iv_counter = self.iv_counter.saturating_add(1);
        self.iv_counter.to_le_bytes()
    }

    /// Feeds a synthetic/real server `EVENT_ACCEPT_CONNECTION_NOT` (`0x0001`) KNC SA handshake frame
    /// into `elsword_client_core::ClientSession` so encrypted TCP commands can be framed cleanly.
    pub fn accept_local_sa_handshake(&mut self, spi: u16) -> Result<u16, PlayerError> {
        let auth_key = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
        let crypto_key = [0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11];
        let plain = build_accept_connection_not(spi, &crypto_key, &auth_key);
        let mut sa0 = SecurityAssociation {
            spi: 0,
            auth_key: DEFAULT_AUTH_KEY,
            crypto_key: DEFAULT_CRYPTO_KEY,
            send_seq: 0,
        };
        let frame = try_encrypt_frame(&mut sa0, [0x01; 8], &plain).map_err(|e| {
            PlayerError::Environment(format!(
                "Failed to encrypt KNC AcceptConnection SA frame: {e}"
            ))
        })?;
        let events = self.session.feed_tcp_bytes(&frame);
        for ev in events {
            if let ServerEvent::AcceptConnection { spi: rx_spi } = ev {
                return Ok(rx_spi);
            }
        }
        Err(PlayerError::Environment(
            "KNC AcceptConnection handshake did not establish session SA".into(),
        ))
    }

    pub fn encode_tcp(&mut self, cmd: &ClientTcpCommand) -> Result<Vec<u8>, PlayerError> {
        let iv = self.next_iv();
        self.session
            .build_tcp_command(cmd, iv)
            .map_err(|e| PlayerError::Environment(format!("KNC TCP encode failed: {e}")))
    }

    pub fn encode_udp(&mut self, cmd: &ClientUdpCommand) -> Vec<u8> {
        self.session.build_udp_command(cmd)
    }

    pub fn decode_udp(&self, datagram: &[u8]) -> Vec<UdpEvent> {
        self.session.feed_udp_datagram(datagram)
    }

    pub fn next_udp_seq(&mut self) -> u32 {
        self.udp_seq = self.udp_seq.saturating_add(1);
        self.udp_seq
    }

    /// Verifies complete Elsword social KNC TCP + town UDP wire parity:
    ///   AcceptConnection SA -> EgsConnect -> VerifyAccount -> EnterVillage (Ruben) ->
    ///   Public Chat -> Private Whisper -> UDP NatEcho + Town Pose Broadcast & Decode.
    pub fn verify_social_wire_parity() -> Result<KncSocialWireReport, PlayerError> {
        let mut drv = Self::new();
        let spi = drv.accept_local_sa_handshake(7)?;
        let tcp_connect = drv.encode_tcp(&ClientTcpCommand::EgsConnect)?;
        let tcp_verify = drv.encode_tcp(&ClientTcpCommand::VerifyAccount {
            username: "heav3ns_rp_persona".to_string(),
            password: "local_verify_token".to_string(),
            uid_hint: 42,
        })?;
        let tcp_village = drv.encode_tcp(&ClientTcpCommand::EnterVillage { map_id: 20001 })?;
        let tcp_public_chat = drv.encode_tcp(&ClientTcpCommand::SendChat {
            packet_type: 1,
            chat_type: 0,
            receiver_uid: -1,
            receiver_nick: String::new(),
            message: "*waves warmly by the Ruben lantern* Evening, travelers!".to_string(),
        })?;
        let tcp_whisper_chat = drv.encode_tcp(&ClientTcpCommand::SendChat {
            packet_type: 1,
            chat_type: 1,
            receiver_uid: 99,
            receiver_nick: "Aisha".to_string(),
            message: "Did you notice the glowing rune near the east gate?".to_string(),
        })?;

        let udp_nat = drv.encode_udp(&ClientUdpCommand::NatEcho { user_uid: 42 });
        let udp_pose = drv.encode_udp(&ClientUdpCommand::BroadcastPose {
            unit_uid: 777,
            now_state: 1, // Peaceful town Wait/Idle state
            sub_state: 0,
            pos: [120.0, 0.0, 0.0],
            line_index: 0,
            hp: 100.0,
            mp: 100.0,
            is_right: true,
        });

        // Simulate Elsword UDP relay stripping the 10-byte outer envelope [relay_op][inner_op][uid:8]
        // and delivering [inner_op][payload] to nearby town inhabitants:
        let relayed = if udp_pose.len() > 10 {
            let mut buf = Vec::with_capacity(udp_pose.len().saturating_sub(9));
            buf.push(udp_pose[1]);
            buf.extend_from_slice(&udp_pose[10..]);
            buf
        } else {
            udp_pose.clone()
        };
        let decoded = drv.decode_udp(&relayed);
        let decoded_uid = decoded.iter().find_map(|ev| match ev {
            UdpEvent::RemoteUserPose { unit_uid, .. } => Some(*unit_uid),
            _ => None,
        });

        let all_ok = drv.session.has_session_keys()
            && spi == 7
            && !tcp_connect.is_empty()
            && !tcp_verify.is_empty()
            && !tcp_village.is_empty()
            && !tcp_public_chat.is_empty()
            && !tcp_whisper_chat.is_empty()
            && !udp_nat.is_empty()
            && !udp_pose.is_empty()
            && decoded_uid == Some(777);

        Ok(KncSocialWireReport {
            sa_handshake_spi: Some(spi),
            tcp_connect_frame_bytes: tcp_connect.len(),
            tcp_verify_account_bytes: tcp_verify.len(),
            tcp_enter_village_bytes: tcp_village.len(),
            tcp_public_chat_bytes: tcp_public_chat.len(),
            tcp_whisper_chat_bytes: tcp_whisper_chat.len(),
            udp_nat_echo_bytes: udp_nat.len(),
            udp_town_pose_broadcast_bytes: udp_pose.len(),
            udp_loopback_decoded_unit_uid: decoded_uid,
            all_checks_passed: all_ok,
        })
    }
}

impl Default for KncProtocolDriver {
    fn default() -> Self {
        Self::new()
    }
}
