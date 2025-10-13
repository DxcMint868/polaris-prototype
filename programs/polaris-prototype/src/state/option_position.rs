use anchor_lang::prelude::*;

/// Position: represents a trader's open option position
/// Each position corresponds to POT tokens held by the trader
/// PDA seeds: [b"position", series.key(), owner.key()]
#[account]
#[derive(Debug)]
pub struct OptionPosition {
    /// Owner of this position
    pub owner: Pubkey,

    /// PDA of OptionSeries this position belongs to
    pub series: Pubkey,

    /// PDA of Pool that issued that underwrite the option position
    pub pool: Pubkey,

    /// Size: number of option contracts (scaled by ORDER_SIZE_SCALE)
    /// Example: 1.5 contracts = 1_500_000
    pub order_size: u64,

    /// Premium paid when opening the position (micro-USDC)
    pub premium_paid: u64,

    /// The timestamp when position was opened
    pub open_timestamp: i64,

    /// Whether the position has been exercised
    pub is_exercised: bool,

    /// Exercise timestamp (if exercised)
    pub exercise_timestamp: Option<i64>,

    /// Estimated maximum payout reserved for this position (USDC)
    pub max_payout_estimate: u64,

    /// Payout received at settlement (USDC, 0 if OTM)
    pub payout_usdc_amount: u64,

    /// PDA bump
    pub bump: u8,

    /// Reserved for future fields
    pub reserved: [u8; 32],
}

impl Space for OptionPosition {
    const INIT_SPACE: usize = (
        8    // anchor discriminator
            + 32 // owner (Pubkey)
            + 32 // series (Pubkey)
            + 32 // pool (Pubkey)
            + 8  // size (u64)
            + 8  // premium_paid (u64)
            + 8  // open_timestamp (i64)
            + 1  // is_exercised (bool)
            + 9  // exercise_timestamp: Option<i64> (1 + 8)
            + 8  // max_payout_estimate (u64)
            + 8  // payout (u64)
            + 1  // bump (u8)
            + 32
        // reserved ([u8; 32])
    );
}
