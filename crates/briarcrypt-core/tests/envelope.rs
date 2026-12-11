use briarcrypt_core::vault::envelope::{Envelope, FormatError, PasswordSlot, decode, encode};
use proptest::prelude::*;

const PASSWORD: &str = include_str!("fixtures/password.hex");
const RECOVERY: &str = include_str!("fixtures/reserved-recovery.hex");
const SLOT_COUNT: usize = 29;
const FIRST_SLOT: usize = 30;
const NEXT_SLOT: usize = 165;
const CIPHERTEXT_LENGTH: usize = 189;

fn vector(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .flat_map(|field| (0..field.len()).step_by(2).map(move |i| &field[i..i + 2]))
        .map(|byte| u8::from_str_radix(byte, 16).unwrap())
        .collect()
}

#[test]
fn golden_wire_layout_and_original_header() {
    let reserved = [0x66; 120];
    for (fixture, recovery) in [(PASSWORD, None), (RECOVERY, Some(&reserved))] {
        let expected = Envelope {
            vault_id: [0x11; 16],
            key_epoch: 0x12345678,
            password: PasswordSlot {
                salt: [0x22; 16],
                memory_kib: 65_536,
                iterations: 3,
                lanes: 1,
                commitment: [0x33; 32],
                nonce: [0x44; 24],
                wrapped_dek: [0x55; 48],
            },
            recovery,
            payload_nonce: [0x77; 24],
            ciphertext: &[0x88; 17],
        };
        let bytes = vector(fixture);
        let decoded = decode(&bytes).unwrap();
        assert_eq!(decoded.envelope, expected);
        assert_eq!(decoded.header, &bytes[..bytes.len() - 17]);
        assert_eq!(encode(&expected).unwrap(), bytes);
    }
}

fn slot() -> impl Strategy<Value = PasswordSlot> {
    (
        any::<[u8; 16]>(),
        65_536..=1_048_576u32,
        3..=10u32,
        1..=4u32,
        any::<[u8; 32]>(),
        any::<[u8; 24]>(),
        any::<[u8; 48]>(),
    )
        .prop_map(
            |(salt, memory_kib, iterations, lanes, commitment, nonce, wrapped_dek)| PasswordSlot {
                salt,
                memory_kib,
                iterations,
                lanes,
                commitment,
                nonce,
                wrapped_dek,
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    // Feature: briarcrypt, Property 2: Envelope round trip
    #[test]
    fn envelope_round_trip(
        vault_id in any::<[u8; 16]>(),
        key_epoch in 1..=u32::MAX,
        password in slot(),
        recovery in proptest::option::of(any::<[u8; 120]>()),
        payload_nonce in any::<[u8; 24]>(),
        ciphertext in proptest::collection::vec(any::<u8>(), 16..512),
    ) {
        let input = Envelope {
            vault_id,
            key_epoch,
            password,
            recovery: recovery.as_ref(),
            payload_nonce,
            ciphertext: &ciphertext,
        };
        let encoded = encode(&input).unwrap();
        prop_assert_eq!(decode(&encoded).unwrap().envelope, input);
    }

    // Feature: briarcrypt, Property 4: Structural rejection before key derivation
    #[test]
    fn malformed_framing_and_kdf_are_rejected(
        cut in 0..214usize,
        suffix in proptest::collection::vec(any::<u8>(), 1..32),
        version in 2..=u16::MAX,
        length in 67_108_881..=u64::MAX,
        memory in prop_oneof![0..65_536u32, 1_048_577..=u32::MAX],
        iterations in prop_oneof![0..3u32, 11..=u32::MAX],
        lanes in prop_oneof![Just(0u32), 5..=u32::MAX],
    ) {
        let valid = vector(PASSWORD);
        prop_assert_eq!(decode(&valid[..cut]), Err(FormatError::Truncated));
        let mut trailing = valid.clone();
        trailing.extend(suffix);
        prop_assert_eq!(decode(&trailing), Err(FormatError::TrailingBytes));

        let cases: [(usize, &[u8], FormatError); 7] = [
            (7, &version.to_le_bytes(), FormatError::UnsupportedVersion(version)),
            (25, &[0; 4], FormatError::InvalidEpoch),
            (CIPHERTEXT_LENGTH, &length.to_le_bytes(), FormatError::InvalidPayloadLength),
            (CIPHERTEXT_LENGTH, &15u64.to_le_bytes(), FormatError::InvalidPayloadLength),
            (49, &memory.to_le_bytes(), FormatError::InvalidKdfParameters),
            (53, &iterations.to_le_bytes(), FormatError::InvalidKdfParameters),
            (57, &lanes.to_le_bytes(), FormatError::InvalidKdfParameters),
        ];
        for (offset, value, error) in cases {
            let mut invalid = valid.clone();
            invalid[offset..offset + value.len()].copy_from_slice(value);
            prop_assert_eq!(decode(&invalid), Err(error));
        }
    }
}

#[test]
fn rejects_invalid_slot_lists_and_lengths() {
    let valid = vector(RECOVERY);
    for (offset, byte, error) in [
        (SLOT_COUNT, 0, FormatError::InvalidSlotList),
        (SLOT_COUNT, 9, FormatError::InvalidSlotList),
        (FIRST_SLOT, 3, FormatError::InvalidSlotList),
        (FIRST_SLOT + 1, 131, FormatError::InvalidSlotLength),
        (NEXT_SLOT, 1, FormatError::InvalidSlotList),
        (NEXT_SLOT, 2, FormatError::UnsupportedSlotType(2)),
        (NEXT_SLOT, 4, FormatError::UnsupportedSlotType(4)),
        (NEXT_SLOT + 1, 119, FormatError::InvalidSlotLength),
        (NEXT_SLOT + 2, 255, FormatError::HeaderTooLarge),
    ] {
        let mut invalid = valid.clone();
        invalid[offset] = byte;
        assert_eq!(decode(&invalid), Err(error));
    }
    let mut duplicate = valid.clone();
    duplicate[SLOT_COUNT] = 3;
    duplicate.splice(
        NEXT_SLOT..NEXT_SLOT,
        valid[NEXT_SLOT..NEXT_SLOT + 123].iter().copied(),
    );
    assert_eq!(decode(&duplicate), Err(FormatError::InvalidSlotList));
}

#[test]
fn encoder_refuses_invalid_input() {
    let bytes = vector(PASSWORD);
    let mut envelope = decode(&bytes).unwrap().envelope;
    envelope.ciphertext = &[0; 15];
    assert_eq!(encode(&envelope), Err(FormatError::InvalidPayloadLength));
    envelope.key_epoch = 0;
    assert_eq!(encode(&envelope), Err(FormatError::InvalidEpoch));
    envelope.key_epoch = 1;
    envelope.password.iterations = 11;
    assert_eq!(encode(&envelope), Err(FormatError::InvalidKdfParameters));
}
