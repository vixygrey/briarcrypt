use briarcrypt_core::{
    model::record::{RecordFieldError, RecordId, RecordTimestamp},
    vault::crypto::CryptoRng,
};
use proptest::prelude::*;

#[test]
fn record_id_keeps_leading_zeroes_and_rejects_noncanonical_text() {
    let id = RecordId::from_bytes([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 255]);
    let json = r#""000102030405060708090a0b0c0d0eff""#;
    assert_eq!(serde_json::to_string(&id).unwrap(), json);
    assert_eq!(serde_json::from_str::<RecordId>(json).unwrap(), id);
    for invalid in [
        "000102030405060708090A0B0C0D0EFF",
        "000102030405060708090a0b0c0d0efg",
        "000102030405060708090a0b0c0d0ef",
        "000102030405060708090a0b0c0d0eff0",
        "000102030405060708090a0b0c0d0eff ",
        "000102030405060708090a0b0c0d0eé",
    ] {
        assert_eq!(invalid.parse::<RecordId>(), Err(RecordFieldError::Id));
        assert!(
            serde_json::from_str::<RecordId>(&serde_json::to_string(invalid).unwrap()).is_err()
        );
    }
}

#[test]
fn id_generation_uses_all_sixteen_bytes_and_propagates_rng_failure() {
    struct Source(u8);

    impl CryptoRng for Source {
        type Error = &'static str;

        fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
            for byte in bytes {
                *byte = self.0;
                self.0 = self.0.checked_add(1).ok_or("entropy unavailable")?;
            }
            Ok(())
        }
    }

    let mut rng = Source(235);
    let id = RecordId::generate(&mut rng).unwrap();
    assert_eq!(
        id.as_bytes(),
        &std::array::from_fn(|index| 235 + index as u8)
    );
    assert_eq!(RecordId::generate(&mut rng), Err("entropy unavailable"));
}

#[test]
fn timestamp_round_trips_whole_seconds_with_canonical_utc_output() {
    let epoch = RecordTimestamp::from_unix_seconds(0).unwrap();
    assert_eq!(
        serde_json::to_string(&epoch).unwrap(),
        r#""1970-01-01T00:00:00Z""#
    );
    assert_eq!("1970-01-01T00:00:00+00:00".parse(), Ok(epoch));
    let leap_day = serde_json::from_str::<RecordTimestamp>(r#""2024-02-29T23:59:59Z""#).unwrap();
    assert_eq!(
        RecordTimestamp::from_unix_seconds(leap_day.unix_seconds()),
        Ok(leap_day)
    );
    assert!(leap_day > epoch);
    assert!(RecordTimestamp::from_unix_seconds(i64::MIN).is_err());
    assert!(RecordTimestamp::from_unix_seconds(i64::MAX).is_err());
}

#[test]
fn timestamps_reject_invalid_dates_offsets_and_subseconds() {
    for invalid in [
        "2023-02-29T00:00:00Z",
        "2024-01-01T24:00:00Z",
        "2024-01-01T00:00:00.0Z",
        "2024-01-01T00:00:00+01:00",
        "2024-01-01T00:00:00-00:00",
        "2024-01-01T00:00:00",
        "2024-01-01T00:00:00Z ",
    ] {
        assert_eq!(
            invalid.parse::<RecordTimestamp>(),
            Err(RecordFieldError::Timestamp)
        );
        assert!(
            serde_json::from_str::<RecordTimestamp>(&serde_json::to_string(invalid).unwrap())
                .is_err()
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn id_json_round_trip_preserves_all_bits(bytes in any::<[u8; 16]>()) {
        let id = RecordId::from_bytes(bytes);
        let json = serde_json::to_string(&id).unwrap();
        let restored = serde_json::from_str::<RecordId>(&json).unwrap();
        prop_assert_eq!(*restored.as_bytes(), bytes);
    }
}
