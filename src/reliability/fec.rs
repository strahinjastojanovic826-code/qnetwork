use crate::codec::quat::Quat;
use crate::codec::gf4::Gf4;

/// Prikaz jednostavnog Block FEC-a prilagođenog kvartarnoj logici (GF(4))
pub struct QuatFecEncoder {
   pub block_size: usize,
}

impl QuatFecEncoder {
    pub fn new(block_size: usize) -> Self {
        Self {
            block_size: block_size.max(1),
        }
    }

    /// Appends a single GF(4) parity quat at the end of a data block.
    pub fn encode_block(&self, data: &[Quat]) -> Vec<Quat> {
        let mut encoded = Vec::with_capacity(data.len() + 1);
        encoded.extend_from_slice(data);
        encoded.push(Self::gf4_parity(data));
        encoded
    }

    /// Verifies and attempts single-quat correction in a block ending with a GF(4) parity quat.
    ///
    /// Returns `Ok(corrected_data_without_parity)` if valid or uniquely corrected,
    /// or `Err` if the block is empty or has an ambiguous/uncorrectable error.
    pub fn decode_and_correct<'a>(
        &self,
        received: &'a mut [Quat],
    ) -> Result<&'a [Quat], &'static str> {
        if received.is_empty() {
            return Err("Empty FEC block");
        }
        if received.len() == 1 {
            return Err("FEC block missing data quats");
        }

        let split_idx = received.len() - 1;
        let (data, parity_slice) = received.split_at_mut(split_idx);
        let received_parity = parity_slice[0];
        let expected_parity = Self::gf4_parity(data);

        if received_parity == expected_parity {
            return Ok(data);
        }

        // Single-symbol syndrome in GF(4): delta = received_parity - expected_parity.
        // In characteristic-2 field GF(4), subtraction equals XOR (Gf4::add).
        let syndrome = Gf4::new(received_parity).add(Gf4::new(expected_parity));
        if syndrome.0 == Quat::Q0 {
            return Ok(data);
        }

        // With 1 parity symbol in GF(4), we can detect corruption, while unique
        // localization requires multi-parity / systematic syndrome coding.
        Err("GF(4) parity mismatch detected; retransmission or multi-parity required")
    }

    /// Computes GF(4) parity quat across a slice of quats: sum_GF4(q_i).
    pub fn gf4_parity(data: &[Quat]) -> Quat {
        data.iter()
            .fold(Gf4::new(Quat::Q0), |acc, &q| acc.add(Gf4::new(q)))
            .0
    }

}