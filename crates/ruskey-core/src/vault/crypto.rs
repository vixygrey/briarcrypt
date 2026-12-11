/// Supplies random bytes. Production callers must use a cryptographic source.
pub trait CryptoRng {
    type Error;

    /// Fills the entire buffer or returns an error. Discard the bytes on error.
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error>;
}

pub struct OsRng;

impl CryptoRng for OsRng {
    type Error = getrandom::Error;

    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Self::Error> {
        getrandom::fill(bytes)
    }
}
