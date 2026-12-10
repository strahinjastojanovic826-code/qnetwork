use crate::runtime::errors::NetworkError;
use crate::codec::packet::QuatPacket;
use crate::codec::quat::{Quat, QuatBuffer};

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuatChannel {
    Control = 0,
    Data = 1,
    Priority = 2,
    Custom = 3,
}

impl QuatChannel {
    pub fn to_quat(self) -> Quat {
        match self {
            QuatChannel::Control => Quat::Q0,
            QuatChannel::Data => Quat::Q1,
            QuatChannel::Priority => Quat::Q2,
            QuatChannel::Custom => Quat::Q3,
        }
    }

    pub fn from_quat(quat: Quat) -> Self {
        match quat {
            Quat::Q0 => QuatChannel::Control,
            Quat::Q1 => QuatChannel::Data,
            Quat::Q2 => QuatChannel::Priority,
            Quat::Q3 => QuatChannel::Custom,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketMode {
    Raw,
    Fec,
    RleCompressed,
}

pub struct QuatMuxFrame {
    pub channel: QuatChannel,
    pub mode: PacketMode,
    pub packet: QuatPacket,
}

impl QuatMuxFrame {
    pub fn create(
    channel: QuatChannel,
    mode: PacketMode,
    raw_buffer: &QuatBuffer,
) -> Self {
    let mut final_buffer = QuatBuffer::new();
    final_buffer.push(channel.to_quat());

    let mode_quat = match mode {
        PacketMode::Raw => Quat::Q0,
        PacketMode::Fec => Quat::Q1,
        PacketMode::RleCompressed => Quat::Q2,
    };
    final_buffer.push(mode_quat);

    match mode {
        PacketMode::Raw => {
            for &q in raw_buffer.iter() {
                final_buffer.push(q);
            }
        }
        PacketMode::Fec => {
            let encoder = crate::reliability::fec::QuatFecEncoder::new(
                raw_buffer.len().max(1),
            );
            for q in encoder.encode_block(raw_buffer.as_ref()) {
                final_buffer.push(q);
            }
        }
        PacketMode::RleCompressed => {
            let compressed_bytes = raw_buffer.compress_rle();
            for byte in compressed_bytes {
                for shift in [6u8, 4, 2, 0] {
                    if let Ok(q) = Quat::try_from((byte >> shift) & 0b11) {
                        final_buffer.push(q);
                    }
                }
            }
        }
    }

    QuatMuxFrame {
        channel,
        mode,
        packet: QuatPacket::new(final_buffer),
    }
}

    pub fn unpack(&self) -> Result<(QuatChannel, PacketMode, QuatBuffer), NetworkError> {
    let quats = self.packet.payload.as_ref();
    if quats.len() < 2 {
        return Err(NetworkError::PackageTooShort);
    }

    let channel = QuatChannel::from_quat(quats[0]);
    let mode = match quats[1] {
        Quat::Q0 => PacketMode::Raw,
        Quat::Q1 => PacketMode::Fec,
        Quat::Q2 => PacketMode::RleCompressed,
        _ => PacketMode::Raw,
    };

    let mut payload_buf = QuatBuffer::new();
    match mode {
        PacketMode::Raw => {
            for &q in &quats[2..] {
                payload_buf.push(q);
            }
        }
        PacketMode::Fec => {
            if quats.len() < 3 {
                return Err(NetworkError::PackageTooShort);
            }
            let mut block = quats[2..].to_vec();
            let encoder = crate::reliability::fec::QuatFecEncoder::new(block.len().max(1));
            let verified = encoder
                .decode_and_correct(&mut block)
                .map_err(|_| NetworkError::ChecksumMismatch)?;
            for &q in verified {
                payload_buf.push(q);
            }
        }
        PacketMode::RleCompressed => {
            let quat_slice = &quats[2..];
            if quat_slice.len() % 4 != 0 {
                return Err(NetworkError::InvalidRleStream);
            }
            let mut packed_bytes = Vec::with_capacity(quat_slice.len() / 4);
            for chunk in quat_slice.chunks_exact(4) {
                let byte = ((chunk[0] as u8) << 6)
                    | ((chunk[1] as u8) << 4)
                    | ((chunk[2] as u8) << 2)
                    | (chunk[3] as u8);
                packed_bytes.push(byte);
            }
            payload_buf = QuatBuffer::decompress_rle(&packed_bytes)?;
        }
    }

    Ok((channel, mode, payload_buf))
    }
}

impl Default for PacketMode {
    fn default() -> Self {
        Self::Raw
    }
}

impl Default for QuatChannel {
    fn default() -> Self {
        Self::Data
    }
}