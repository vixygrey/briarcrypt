//! Known-answer tests for the primitives the vault format depends on, so a
//! dependency upgrade that changes an output fails here (#160).

use argon2::{Algorithm, Argon2, Version};
use hkdf::Hkdf;
use sha2::Sha256;

use super::{
    crypto::{KdfParams, KdfPolicy, SlotContext, encrypt, wrap},
    envelope::PasswordSlot,
};

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn argon2id_matches_the_rfc_9106_test_vector() {
    // RFC 9106, section 5.3.
    let params = argon2::ParamsBuilder::new()
        .m_cost(32)
        .t_cost(3)
        .p_cost(4)
        .data(argon2::AssociatedData::new(&[4; 12]).unwrap())
        .output_len(32)
        .build()
        .unwrap();
    let mut tag = [0; 32];
    Argon2::new_with_secret(&[3; 8], Algorithm::Argon2id, Version::V0x13, params)
        .unwrap()
        .hash_password_into(&[1; 32], &[2; 16], &mut tag)
        .unwrap();
    assert_eq!(
        tag.to_vec(),
        hex("0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659")
    );
}

#[test]
fn hkdf_sha256_matches_rfc_5869_and_splits_info_like_one_string() {
    // RFC 5869, appendix A.1.
    let ikm = [0x0b; 22];
    let salt = hex("000102030405060708090a0b0c");
    let info = hex("f0f1f2f3f4f5f6f7f8f9");
    let hkdf = Hkdf::<Sha256>::new(Some(&salt), &ikm);
    let mut okm = [0; 42];
    hkdf.expand(&info, &mut okm).unwrap();
    assert_eq!(
        okm.to_vec(),
        hex(concat!(
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf",
            "34007208d5b887185865"
        ))
    );
    let mut split = [0; 42];
    hkdf.expand_multi_info(&[&info[..3], &info[3..]], &mut split)
        .unwrap();
    assert_eq!(split, okm);
}

#[test]
fn slot_commitment_and_wrapped_key_are_known_answers() {
    // Production costs, so this pins what wrap computes for a vault: the commitment is
    // HKDF's commitment key, and the wrapped key depends on its wrapping key. The HKDF
    // and XChaCha20-Poly1305 steps were checked against an independent implementation,
    // and Argon2id against RFC 9106 above.
    let vault_id = [0x11; 16];
    let context = SlotContext {
        vault_id: &vault_id,
        epoch: 0x1234_5678,
    };
    let mut slot = PasswordSlot {
        salt: [0x22; 16],
        memory_kib: KdfParams::default().memory_kib,
        iterations: KdfParams::default().iterations,
        lanes: KdfParams::default().lanes,
        commitment: [0; 32],
        nonce: [0x44; 24],
        wrapped_dek: [0; 48],
    };
    wrap(
        KdfPolicy::Production,
        &context,
        &mut slot,
        "correct horse",
        &[0x55; 32],
    )
    .unwrap();
    assert_eq!(
        slot.commitment.to_vec(),
        hex("ad30e622979eef2168385e193470848915b673f385dcccade672daf666054182")
    );
    assert_eq!(
        slot.wrapped_dek.to_vec(),
        hex(concat!(
            "64d0d94170629d813da51a03ceb1b0ab20fc099100d4af890921e07a611fec18",
            "ee22db200d34ccf6365f198bf070c258"
        ))
    );
}

#[test]
fn payload_encryption_is_a_known_answer() {
    let sealed = encrypt(&[0x66; 32], &[0x77; 24], b"header".to_vec(), b"snapshot").unwrap();
    assert_eq!(
        sealed,
        hex("68656164657215003a93975a30933b65f0c079826bbbb43acce65b7ed39f")
    );
}
