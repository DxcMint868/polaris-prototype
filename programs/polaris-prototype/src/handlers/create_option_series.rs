/// Create a new option series (strike/expiry combination)
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

use crate::constants::*;
use crate::errors::{LiquidityError, TokenError, TradingError};
use crate::state::{OptionSeries, OptionType, Pool};

#[derive(Accounts)]
#[instruction(underlying_asset_mint: Pubkey, strike_price: u64, expiry_timestamp: i64, option_type: u8)]
pub struct CreateOptionSeries<'info> {
    #[account(
        seeds = [PREFIX_POOL, pool.admin.as_ref(), pool.usdc_mint.as_ref()],
        bump = pool.bump,
    constraint = !pool.paused @ LiquidityError::PoolPaused,
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        init,
        payer = payer,
        space = OptionSeries::INIT_SPACE,
        seeds = [
            PREFIX_OPTION_SERIES,
            pool.key().as_ref(),
            underlying_asset_mint.key().as_ref(),
            &strike_price.to_le_bytes(),
            &expiry_timestamp.to_le_bytes(),
            &[option_type],
        ],
        bump
    )]
    pub option_series: Account<'info, OptionSeries>,

    #[account(
        init,
        payer = payer,
        seeds = [
            b"pot_mint",
            option_series.key().as_ref(),
        ],
        bump,
        mint::decimals = 6,
        mint::authority = option_series,
    )]
    pub pot_mint: Account<'info, Mint>,

    /// Underlying asset mint (e.g., ETH, SOL)
    pub underlying_asset_mint: Account<'info, Mint>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn process(
    ctx: Context<CreateOptionSeries>,
    underlying_asset_mint: Pubkey,
    strike_price: u64,
    expiry_timestamp: i64,
    option_type: u8,
) -> Result<()> {
    let pool = &ctx.accounts.pool;
    let option_series = &mut ctx.accounts.option_series;
    let clock = Clock::get()?;

    // Validate inputs
    require!(
        underlying_asset_mint == ctx.accounts.underlying_asset_mint.key(),
        TokenError::InvalidMint
    );

    require!(strike_price > 0, TradingError::InvalidStrike);

    require!(
        expiry_timestamp > clock.unix_timestamp,
        TradingError::InvalidExpiry
    );

    require!(
        option_type == 0 || option_type == 1,
        TradingError::InvalidOptionType
    );

    // Initialize series
    option_series.pool = pool.key();
    option_series.underlying_asset_mint = underlying_asset_mint;
    option_series.quote_asset_mint = pool.usdc_mint;
    option_series.strike_price = strike_price;
    option_series.expiry_timestamp = expiry_timestamp;
    option_series.option_type = if option_type == 0 {
        OptionType::Call
    } else {
        OptionType::Put
    };
    option_series.option_token_mint = ctx.accounts.pot_mint.key();
    option_series.option_token_supply = 0;
    option_series.is_listed = true;
    option_series.bump = ctx.bumps.option_series;
    option_series.reserved = [0; 64];

    msg!("Created option series: {}", option_series.key());
    msg!(
        "Strike: {}, Expiry: {}, Type: {}",
        strike_price,
        expiry_timestamp,
        option_type
    );
    msg!("POT mint: {}", ctx.accounts.pot_mint.key());

    Ok(())
}
