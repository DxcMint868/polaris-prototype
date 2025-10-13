#![allow(unexpected_cfgs, deprecated)]

pub mod constants;
pub mod errors;
pub mod events;
pub mod handlers;
pub mod state;
pub mod types;
pub mod utils;

use anchor_lang::prelude::*;
use handlers::*;

declare_id!("HdC6LZCzYPrvj2yT23VneD49jN1mMffKHPDoy4EyMMbs");

#[program]
pub mod polaris_prototype {
    use super::*;

    /// Initialize a new liquidity pool
    pub fn initialize_pool(ctx: Context<InitializePool>) -> Result<()> {
        handlers::initialize_pool::handler(ctx)
    }

    /// Create a new option series (strike/expiry combination)
    pub fn create_option_series(
        ctx: Context<CreateOptionSeries>,
        underlying_asset_mint: Pubkey,
        strike_price: u64,
        expiry_timestamp: i64,
        option_type: u8,
    ) -> Result<()> {
        handlers::create_option_series::process(
            ctx,
            underlying_asset_mint,
            strike_price,
            expiry_timestamp,
            option_type,
        )
    }

    /// Add liquidity to the pool and receive LP tokens
    pub fn add_liquidity(ctx: Context<AddLiquidity>, amount: u64) -> Result<()> {
        handlers::add_liquidity::process(ctx, amount)
    }

    /// Remove liquidity after cooldown period (single-transaction withdraw)
    pub fn remove_liquidity(ctx: Context<CompleteWithdrawal>, lp_shares: u64) -> Result<()> {
        handlers::remove_liquidity::process(ctx, lp_shares)
    }

    /// Buy an option using an off-chain signed quote
    pub fn buy_option(ctx: Context<BuyOption>, quote: types::OffchainQuote) -> Result<()> {
        handlers::buy_option::process(ctx, quote)
    }

    /// Exercise (settle) an option at expiry
    pub fn exercise_option(ctx: Context<ExerciseOption>, settlement_price: u128) -> Result<()> {
        handlers::exercise_option::process(ctx, settlement_price)
    }

    /// Test verify_quote_signature function
    pub fn verify_quote_signature(
        ctx: Context<TestVerifyQuote>,
        quote: types::OffchainQuote,
    ) -> Result<()> {
        handlers::buy_option::test_verify_quote(ctx, quote)
    }

    /// Toggle pool pause state (admin only)
    pub fn toggle_pause(ctx: Context<TogglePause>) -> Result<()> {
        handlers::admin::toggle_pause_handler(ctx)
    }

    /// Update quote authority signer (admin only)
    pub fn update_quote_authority(ctx: Context<UpdateQuoteAuthority>) -> Result<()> {
        handlers::admin::update_quote_authority_handler(ctx)
    }

    /// Withdraw accumulated fees to treasury/operations (admin only)
    pub fn withdraw_fees(ctx: Context<WithdrawFees>) -> Result<()> {
        handlers::admin::withdraw_fees_handler(ctx)
    }
}
