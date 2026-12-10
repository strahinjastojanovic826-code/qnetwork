use proptest::prelude::*;
use qnetwork::codec::gf4::{encode_gf4_block, gf4_parity, Gf4};
use qnetwork::codec::mux::{PacketMode, QuatChannel, QuatMuxFrame};
use qnetwork::codec::packet::QuatPacket;
use qnetwork::codec::quat::{Quat, QuatBuffer};
use qnetwork::codec::serde::QuatSerde;
use qnetwork::codec::stream::StreamDecoder;
use qnetwork::runtime::hardening::parse_frame_safe;

fn quat_strategy() -> impl Strategy<Value = Quat> {
    (0u8..=3u8).prop_map(|v| Quat::try_from(v).expect("0..=3 must be a valid Quat"))
}

fn quat_buffer_strategy(max_len: usize) -> impl Strategy<Value = QuatBuffer> {
    prop::collection::vec(quat_strategy(), 0..=max_len).prop_map(QuatBuffer::from)
}

proptest! {
    #[test]
    fn prop_quat_pack_unpack_roundtrip(buf in quat_buffer_strategy(1024)) {
        let total_quats = buf.len();
        let packed = buf.pack();
        let expected_packed_len = (total_quats + 3) / 4;
        prop_assert_eq!(packed.len(), expected_packed_len);

        let unpacked = QuatBuffer::unpack(&packed, total_quats)
            .expect("Unpacking valid packed quats must succeed");
        prop_assert_eq!(unpacked.as_ref(), buf.as_ref());
    }

    #[test]
    fn prop_u32_quat_serde_roundtrip(value in any::<u32>()) {
        let quats = value.to_quats();
        prop_assert_eq!(quats.len(), 16);

        let restored = u32::from_quats(&quats)
            .expect("16 quats must reconstruct u32");
        prop_assert_eq!(restored, value);
    }

    #[test]
    fn prop_rle_roundtrip(buf in quat_buffer_strategy(1024)) {
        let compressed = buf.compress_rle();
        prop_assert_eq!(compressed.len() % 2, 0);

        let decompressed = QuatBuffer::decompress_rle(&compressed)
            .expect("RLE compressed output must decompress cleanly");
        prop_assert_eq!(decompressed.as_ref(), buf.as_ref());
    }

    #[test]
    fn prop_packet_serialize_deserialize_and_safe_parse(buf in quat_buffer_strategy(512)) {
        let packet = QuatPacket::new(buf.clone());
        let wire = packet.serialize();

        let parsed_safe = parse_frame_safe(&wire)
            .expect("Serialized Q4 frame must pass safe header and CRC validation");
        prop_assert_eq!(parsed_safe.quat_count, buf.len());
        prop_assert_eq!(parsed_safe.payload_bytes.len(), (buf.len() + 3) / 4);

        let deserialized = QuatPacket::deserialize(&wire)
            .expect("Serialized Q4 frame must deserialize");
        prop_assert_eq!(deserialized.as_ref().as_ref(), buf.as_ref());
    }

    #[test]
    fn prop_stream_decoder_arbitrary_chunks(
        packets_raw in prop::collection::vec(quat_buffer_strategy(128), 1..=16),
        chunk_sizes in prop::collection::vec(1usize..=17, 1..=256),
    ) {
        let mut stream = Vec::new();
        for buf in &packets_raw {
            let pkt = QuatPacket::new(buf.clone());
            stream.extend_from_slice(&pkt.serialize());
        }

        let mut decoder = StreamDecoder::new();
        let mut decoded_packets = Vec::new();
        let mut cursor = 0usize;
        let mut chunk_idx = 0usize;

        while cursor < stream.len() {
            let step = chunk_sizes[chunk_idx % chunk_sizes.len()].max(1);
            chunk_idx += 1;
            let end = (cursor + step).min(stream.len());
            let mut batch = decoder.feed(&stream[cursor..end]);
            decoded_packets.append(&mut batch);
            cursor = end;
        }

        prop_assert_eq!(decoded_packets.len(), packets_raw.len());
        for (got, expected) in decoded_packets.iter().zip(packets_raw.iter()) {
            prop_assert_eq!(got.as_ref().as_ref(), expected.as_ref());
        }
    }

    #[test]
    fn prop_mux_modes_roundtrip(
        buf in quat_buffer_strategy(256),
        chan_idx in 0u8..=3u8,
        mode_idx in 0u8..=2u8,
    ) {
        let channel = match chan_idx {
            0 => QuatChannel::Control,
            1 => QuatChannel::Data,
            2 => QuatChannel::Priority,
            _ => QuatChannel::Custom,
        };
        let mode = match mode_idx {
            0 => PacketMode::Raw,
            1 => PacketMode::Fec,
            _ => PacketMode::RleCompressed,
        };

        let frame = QuatMuxFrame::create(channel, mode, &buf);
        let (out_channel, out_mode, out_buf) = frame
            .unpack()
            .expect("Mux frame unpack must succeed for valid payload");

        prop_assert_eq!(out_channel, channel);
        prop_assert_eq!(out_mode, mode);
        prop_assert_eq!(out_buf.as_ref(), buf.as_ref());
    }

    #[test]
    fn prop_gf4_field_identities(a in quat_strategy(), b in quat_strategy(), c in quat_strategy()) {
        let ga = Gf4::new(a);
        let gb = Gf4::new(b);
        let gc = Gf4::new(c);

        // Commutativity and associativity of addition in GF(4)
        prop_assert_eq!(ga.add(gb), gb.add(ga));
        prop_assert_eq!(ga.add(gb).add(gc), ga.add(gb.add(gc)));

        // Additive identity Q0
        prop_assert_eq!(ga.add(Gf4::new(Quat::Q0)), ga);

        // Commutativity of multiplication and distributivity over GF(4) addition
        prop_assert_eq!(ga.mul(gb), gb.mul(ga));
        prop_assert_eq!(
            ga.mul(gb.add(gc)),
            ga.mul(gb).add(ga.mul(gc))
        );

        // Multiplicative inverse for non-zero elements
        if let Some(inv_a) = ga.inv() {
            prop_assert_eq!(ga.mul(inv_a), Gf4::new(Quat::Q1));
        } else {
            prop_assert_eq!(a, Quat::Q0);
        }
    }

    #[test]
    fn prop_gf4_block_parity(buf in quat_buffer_strategy(256)) {
        let parity = gf4_parity(buf.as_ref());
        let encoded = encode_gf4_block(&buf);
        prop_assert_eq!(encoded.len(), buf.len() + 1);
        prop_assert_eq!(encoded.quats.last().copied(), Some(parity));

        // Adding the parity quat once more in GF(4) cancels it out to Q0.
        let cancel_check = gf4_parity(encoded.as_ref());
        prop_assert_eq!(cancel_check, Quat::Q0);
    }

    #[test]
    fn prop_arbitrary_bytes_never_panic_parser(bytes in prop::collection::vec(any::<u8>(), 0..=2048)) {
        let _ = parse_frame_safe(&bytes);
        let _ = QuatPacket::deserialize(&bytes);
        let _ = QuatBuffer::decompress_rle(&bytes);
    }
}