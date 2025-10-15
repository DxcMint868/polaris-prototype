use anchor_lang::prelude::*;

/// QuoteAuthority: stores the off-chain pricing signer's public key and nonce tracking.
/// The off-chain service signs quotes; the program verifies signatures and prevents replay.
/// PDA seeds: [PREFIX_QUOTE_AUTHORITY]
#[account]
#[derive(Debug)]
pub struct QuoteAuthority {
    /// Admin who can update the signer
    pub admin: Pubkey,

    /// Current off-chain signer's public key
    pub signer: Pubkey,

    /// Last used nonce (incremental, to prevent replay)
    pub last_nonce: u64,

    /// PDA bump
    pub bump: u8,

    /// Reserved for future use
    pub reserved: [u8; 64],
}

impl Space for QuoteAuthority {
    const INIT_SPACE: usize = (
        8   // anchor discriminator
        + 32 // admin (Pubkey)
        + 32 // signer (Pubkey)
        + 8  // last_nonce (u64)
        + 1  // bump (u8)
        + 64
        // reserved ([u8;64])
    );
}
