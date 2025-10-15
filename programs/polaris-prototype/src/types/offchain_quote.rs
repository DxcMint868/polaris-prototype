use crate::errors::QuoteError;
use anchor_lang::prelude::*;
use brine_ed25519::sig_verify;
use hex;
use base64;


/// Off-chain quote payload signed by the quote authority.
/// This struct is serialized into instruction data for buy_option.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct OffchainQuote {
    /// Schema version for forward compatibility.
    pub version: u8,

    /// Buyer (must match transaction signer).
    pub buyer: Pubkey,

    /// Underlying asset mint (e.g., ETH) the option references.
    pub underlying_asset_mint: Pubkey,

    /// Strike price denominated in micro-USDC per underlying unit (1 USDC = 1_000_000).
    pub strike_price: u64,

    /// Expiry timestamp as Unix seconds.
    pub expiry_timestamp: i64,

    /// Option type (0 = Call, 1 = Put).
    pub option_type: u8,

    /// Size (number of option contracts, scaled by ORDER_SIZE_SCALE).
    pub size: u64,

    /// Premium the buyer will pay (scaled using PREMIUM_PRICE_SCALE / USDC decimals).
    pub premium: u64,

    /// Off-chain estimated max payout in pool quote currency (USDC lamports).
    pub max_payout: u64,

    /// Option delta in basis points (1.0 == 100). Signed for puts (< 0).
    pub greeks_delta_bps: i64,

    /// Timestamp when the quote was generated (Unix seconds).
    pub timestamp: i64,

    /// Monotonic nonce used to prevent replay attacks.
    pub nonce: u64,

    /// Ed25519 signature over the serialized quote data
    pub signature: [u8; 64],
}

impl OffchainQuote {
    /// Hash the quote for signature verification (Keccak-256 over serialized bytes).
    /// The signature field is zeroed before hashing to avoid self-referential data.
    pub fn compute_message_digest(&self) -> Result<[u8; 32]> {
        use anchor_lang::solana_program::keccak;

        let mut quote = self.clone();
        quote.signature = [0u8; 64];

        let data = quote
            .try_to_vec()
            .map_err(|_| QuoteError::InvalidQuoteData)?;

        Ok(keccak::hash(&data).to_bytes())
    }

    pub fn verify_quote_signature(
        &self,
        quote_authority_pubkey: &Pubkey, // Expected pubkey of quote signer (the quote authority)
    ) -> Result<()> {
        // Convert Pubkey to [u8; 32]
        let pubkey_bytes = quote_authority_pubkey.to_bytes();
        let message = self.message_digest()?;

        sig_verify(&pubkey_bytes, &self.signature, &message)
            .map_err(|_| QuoteError::InvalidSignature)?;

        Ok(())
    }
}
