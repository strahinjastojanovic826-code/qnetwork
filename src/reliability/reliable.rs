use crate::codec::packet::QuatPacket;
use crate::codec::quat::{Quat, QuatBuffer};
use crate::reliability::arq::{ArqFrame, ReliableArqEngine};
use crate::runtime::errors::NetworkError;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::Duration;

pub struct ReliableUdpSocket {
    socket: crate::transport::socket::QuatUdpSocket,
    arq: ReliableArqEngine,
    targets: HashMap<u32, String>,
}

impl ReliableUdpSocket {
    pub fn bind(addr: &str, max_retries: u32) -> Result<Self, NetworkError> {
        let socket = crate::transport::socket::QuatUdpSocket::bind(addr)?;
        let ack_timeout = Duration::from_millis(500);
        Ok(Self {
            socket,
            arq: ReliableArqEngine::new(4, ack_timeout, max_retries),
            targets: HashMap::new(),
        })
    }

    /// Sends a payload reliably using ARQ sequence tracking and FEC framing.
    pub fn send_reliable(
        &mut self,
        payload: &QuatBuffer,
        target_addr: &str,
    ) -> Result<u32, NetworkError> {
        let frame: ArqFrame = self.arq.prepare_send(payload);
        let seq = frame.seq;
        let wire_packet = Self::encode_arq_wire_packet(&frame);
        self.socket.send_to(&wire_packet, target_addr)?;
        self.targets.insert(seq, target_addr.to_string());
        Ok(seq)
    }

    /// Processes an incoming ACK sequence number and removes it from pending retries.
    pub fn ack(&mut self, seq: u32) -> bool {
        let removed = self.arq.on_ack(seq);
        if removed {
            self.targets.remove(&seq);
        }
        removed
    }

    /// Retransmits any unacknowledged frames whose timeout has expired.
    pub fn drive_retransmissions(&mut self) -> Result<usize, NetworkError> {
        let due_frames = self.arq.collect_retransmissions()?;
        let mut resent = 0;
        for frame in due_frames {
            if let Some(addr) = self.targets.get(&frame.seq) {
                let wire_packet = Self::encode_arq_wire_packet(&frame);
                self.socket.send_to(&wire_packet, addr)?;
                resent += 1;
            }
        }
        Ok(resent)
    }

    /// Receives a packet, decodes the ARQ frame, and returns `(seq, decoded_quats, src_addr)`.
    pub fn recv_reliable(&mut self) -> Result<(u32, QuatBuffer, SocketAddr), NetworkError> {
        let (packet, src_addr) = self.socket.recv_from()?;
        let frame = Self::decode_arq_wire_packet(&packet)?;
        let (seq, unpacked) = self.arq.receive_frame(&frame)?;
        Ok((seq, unpacked, src_addr))
    }

    pub fn pending_count(&self) -> usize {
        self.arq.pending_count()
    }

    fn encode_arq_wire_packet(frame: &ArqFrame) -> QuatPacket {
        let mut buf = QuatBuffer::with_capacity(6 + frame.fec_payload.len() * 4);
        buf.push(Quat::Q3); // ARQ frame marker
        // Encode 4-bit sequence nibble in 2 quats (high 2 bits, low 2 bits).
        let seq_nibble = (frame.seq & 0x0F) as u8;
        let hi = Quat::try_from((seq_nibble >> 2) & 0b11).unwrap_or(Quat::Q0);
        let lo = Quat::try_from(seq_nibble & 0b11).unwrap_or(Quat::Q0);
        buf.push(hi);
        buf.push(lo);

        for &b in &frame.fec_payload {
            for shift in [6u8, 4, 2, 0] {
                let q = Quat::try_from((b >> shift) & 0b11).unwrap_or(Quat::Q0);
                buf.push(q);
            }
        }
        QuatPacket::new(buf)
    }

    fn decode_arq_wire_packet(packet: &QuatPacket) -> Result<ArqFrame, NetworkError> {
        let quats = packet.payload.as_ref();
        if quats.len() < 3 || quats[0] != Quat::Q3 {
            return Err(NetworkError::PackageTooShort);
        }
        let seq = (((quats[1] as u32) & 0b11) << 2) | ((quats[2] as u32) & 0b11);
        let payload_quats = &quats[3..];
        let mut fec_payload = Vec::with_capacity(payload_quats.len().div_ceil(4));
        for chunk in payload_quats.chunks(4) {
            let mut byte = 0u8;
            for (idx, &q) in chunk.iter().enumerate() {
                byte |= (q as u8) << (6 - idx * 2);
            }
            fec_payload.push(byte);
        }
        let orig_quat_count = fec_payload.len().saturating_mul(2);
        Ok(ArqFrame {
            seq,
            fec_payload,
            orig_quat_count,
        })
    }
}