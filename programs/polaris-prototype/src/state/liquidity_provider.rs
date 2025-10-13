use anchor_lang::prelude::*;

/// Liquidity provider tracker
/// PDA seeds: [PREFIX_PROVIDER_COOLDOWN, pool.key(), provider.key()]
#[account]
#[derive(Debug)]
pub struct LiquidityProvider {
    /// Provider address
    pub provider: Pubkey,

    /// Pool the provider interacts with
    pub pool: Pubkey,

    /// Timestamp of the most recent deposit that reset the cooldown
    pub last_deposit_timestamp: i64,

    /// PDA bump
    pub bump: u8,

    /// Reserved for future fields
    pub reserved: [u8; 64],
}

impl Space for LiquidityProvider {
    const INIT_SPACE: usize = (
        8   // anchor discriminator
        + 32 // provider (Pubkey)
        + 32 // pool (Pubkey)
        + 8  // last_deposit_timestamp (i64)
        + 1  // bump (u8)
        + 64 // reserved ([u8;64])
    );
}
