/// Events emitted by PowerDEX options AMM
use anchor_lang::prelude::*;

#[event]
pub struct PoolInitialized {
    pub pool: Pubkey,
    pub admin: Pubkey,
    pub usdc_mint: Pubkey,
    pub lp_mint: Pubkey,
    pub vault: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct LiquidityAdded {
    pub provider: Pubkey,
    pub pool: Pubkey,
    pub usdc_amount: u64,
    pub lp_shares_minted: u64,
    pub timestamp: i64,
}

#[event]
pub struct WithdrawalCompleted {
    pub provider: Pubkey,
    pub pool: Pubkey,
    pub lp_shares_burned: u64,
    pub usdc_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct OptionPurchased {
    pub buyer: Pubkey,
    pub series: Pubkey,
    pub position: Pubkey,
    pub size: u64,
    pub strike: u64,
    pub expiry: i64,
    pub option_type: u8, // 0 = Call, 1 = Put
    pub premium_paid: u64,
    pub timestamp: i64,
}

#[event]
pub struct OptionExcersized {
    pub owner: Pubkey,
    pub series: Pubkey,
    pub position: Pubkey,
    pub size: u64,
    pub payout: u64,
    pub settlement_price: u128,
    pub timestamp: i64,
}

#[event]
pub struct OptionCancelled {
    pub owner: Pubkey,
    pub series: Pubkey,
    pub position: Pubkey,
    pub size: u64,
    pub premium_forfeited: u64,
    pub timestamp: i64,
}

#[event]
pub struct QuoteAuthorityUpdated {
    pub old_authority: Pubkey,
    pub new_authority: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct PoolPausedToggled {
    pub pool: Pubkey,
    pub paused: bool,
    pub timestamp: i64,
}
