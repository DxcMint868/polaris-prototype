/// Buy an option using an off-chain signed quote
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::{
    AccessError, LiquidityError, MathError, OptionError, QuoteError, TokenError, TradingError,
};
use crate::events::OptionPurchased;
use crate::state::{OptionPosition, OptionSeries, Pool, QuoteAuthority};
use crate::types::OffchainQuote;
use crate::utils::{calculate_fee_splits, validate_expiry, validate_quote_timestamp};

#[derive(Accounts)]
#[instruction(quote: OffchainQuote)]
pub struct BuyOption<'info> {
    #[account(
        mut,
        seeds = [PREFIX_POOL, pool.admin.as_ref(), pool.usdc_mint.as_ref()],
        bump = pool.bump,
    constraint = !pool.paused @ LiquidityError::PoolPaused,
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [PREFIX_QUOTE_AUTHORITY],
        bump = quote_authority.bump,
    )]
    pub quote_authority: Account<'info, QuoteAuthority>,

    /// Option series account (must be created separately via create_option_series)
    #[account(
        mut,
        seeds = [
            PREFIX_OPTION_SERIES,
            pool.key().as_ref(),
            quote.underlying_asset_mint.as_ref(),
            &quote.strike_price.to_le_bytes(),
            &quote.expiry_timestamp.to_le_bytes(),
            &[quote.option_type],
        ],
        bump = option_series.bump,
    )]
    pub option_series: Account<'info, OptionSeries>,

    #[account(
        mut,
        seeds = [
            b"pot_mint",
            PREFIX_OPTION_TOKEN_MINT,
            option_series.key().as_ref(),
        ],
        bump,
    )]
    pub option_token_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = buyer,
        space = OptionPosition::INIT_SPACE,
        seeds = [
            PREFIX_OPTION_POSITION,
            option_series.key().as_ref(),
            buyer.key().as_ref(),
        ],
        bump
    )]
    pub position: Account<'info, OptionPosition>,

    #[account(
        mut,
        seeds = [PREFIX_POOL_VAULT, pool.key().as_ref()],
        bump,
    )]
    pub pool_vault: Account<'info, TokenAccount>,

    /// Buyer's USDC account (pays premium)
    #[account(
        mut,
    constraint = buyer_usdc.mint == pool.usdc_mint @ TokenError::InvalidMint,
        constraint = buyer_usdc.owner == buyer.key(),
    )]
    pub buyer_usdc: Account<'info, TokenAccount>,

    /// Buyer's POT token account (receives option tokens)
    #[account(
        mut,
    constraint = buyer_pot.mint == option_token_mint.key() @ TokenError::InvalidMint,
        constraint = buyer_pot.owner == buyer.key(),
    )]
    pub buyer_pot: Account<'info, TokenAccount>,

    /// Underlying asset mint (e.g., ETH)
    pub underlying_asset_mint: Account<'info, Mint>,

    #[account(mut)]
    pub buyer: Signer<'info>,

    // #[account(address = sysvar::instructions::ID)]
    // pub instructions_sysvar: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn process(ctx: Context<BuyOption>, quote: OffchainQuote) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let quote_authority = &mut ctx.accounts.quote_authority;
    let option_series = &mut ctx.accounts.option_series;
    let position = &mut ctx.accounts.position;
    let clock = Clock::get()?;

    // Validation
    // 1. Verify buyer matches quote
    require!(
        quote.buyer == ctx.accounts.buyer.key(),
        AccessError::Unauthorized
    );

    // 2. Verify underlying mint matches
    require!(
        quote.underlying_asset_mint == ctx.accounts.underlying_asset_mint.key(),
        TokenError::InvalidMint
    );

    // 3. Validate quote timestamp (not stale)
    validate_quote_timestamp(quote.timestamp, clock.unix_timestamp)?;

    // 4. Validate expiry is in the future
    validate_expiry(quote.expiry_timestamp, clock.unix_timestamp)?;

    // 5. Verify nonce is fresh for quote_authority (prevents replay)
    require!(
        quote.nonce == quote_authority.last_nonce + 1,
        QuoteError::NonceAlreadyUsed
    );

    // 6. Validate premium
    require!(
        quote.premium >= MIN_PREMIUM_USDC_AMOUNT,
        TradingError::PremiumTooLow
    );

    // 7. Validate size
    require!(
        quote.size > 0 && quote.size <= MAX_CONTRACTS_PER_TRADE * ORDER_SIZE_SCALE,
        TradingError::SizeTooLarge
    );

    // 8. Verify quote signature
    quote.verify_quote_signature(&quote_authority.signer)?;

    // Risk checks
    require!(quote.max_payout > 0, QuoteError::MaxPayoutTooLow);

    let available_liquidity = pool.available_liquidity()?;
    require!(
        quote.max_payout <= available_liquidity,
        LiquidityError::InsufficientPoolLiquidity
    );

    let new_reserved = pool
        .reserved_collateral
        .checked_add(quote.max_payout as u128)
        .ok_or(MathError::Overflow)?;

    // Compute max notional exposure allowed: 0.7 * available_tvl / (max(|delta|, 0.5) * safety_factor)
    let mut greeks_delta_abs = quote.greeks_delta_bps.abs() as u64;
    require!(
        greeks_delta_abs <= MAX_ABSOLUTE_DELTA_RISK,
        QuoteError::InvalidQuoteData
    );
    // Cap minimum delta at MIN_RISK_DELTA (0.5) to avoid excessive exposure
    greeks_delta_abs = greeks_delta_abs.max(MIN_ABSOLUTE_DELTA_RISK);

    // Calculate pool's max notional exposure
    let notional_nominator = (available_liquidity as u128)
        .checked_mul(MAX_POOL_EXPOSURE_BPS as u128)
        .ok_or(MathError::Overflow)?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(MathError::DivisionByZero)?;

    let notional_denominator = (greeks_delta_abs as u128)
        .checked_mul(SAFETY_FACTOR as u128)
        .ok_or(MathError::Overflow)?;

    let max_notional = notional_nominator
        .checked_mul(10_000) // scale by 10,000 (100 for delta, 100 for safety factor)
        .ok_or(MathError::Overflow)?
        .checked_div(notional_denominator)
        .ok_or(MathError::DivisionByZero)?;

    require!(
        new_reserved <= max_notional,
        TradingError::RiskThresholdExceeded
    );

    msg!(
        "Risk check passed: new_reserved = {}, max_notional = {}",
        new_reserved,
        max_notional
    );

    // Calc fee
    let (pool_fee, treasury_fee, operations_fee) = calculate_fee_splits(quote.premium)?;

    // Transfer Premium from buyer to pool vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.buyer_usdc.to_account_info(),
            to: ctx.accounts.pool_vault.to_account_info(),
            authority: ctx.accounts.buyer.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, quote.premium)?;

    // Verify Option Series
    require!(option_series.is_listed, OptionError::NotListed);

    // Mint Option Tokens
    let series_key = option_series.key();
    let seeds = &[
        PREFIX_OPTION_TOKEN_MINT,
        series_key.as_ref(),
        &[ctx.bumps.option_token_mint],
    ];
    let signer_seeds = &[&seeds[..]];

    let mint_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        MintTo {
            mint: ctx.accounts.option_token_mint.to_account_info(),
            to: ctx.accounts.buyer_pot.to_account_info(),
            authority: option_series.to_account_info(),
        },
        signer_seeds,
    );
    token::mint_to(mint_ctx, quote.size)?;

    // Initialize Position
    position.owner = ctx.accounts.buyer.key();
    position.series = option_series.key();
    position.pool = pool.key();
    position.order_size = quote.size;
    position.premium_paid = quote.premium;
    position.open_timestamp = clock.unix_timestamp;
    position.is_exercised = false;
    position.exercise_timestamp = None;
    position.payout_usdc_amount = 0;
    position.max_payout_estimate = quote.max_payout;
    position.bump = ctx.bumps.position;
    position.reserved = [0; 32];

    //  Update State
    option_series.option_token_supply = option_series
        .option_token_supply
        .checked_add(quote.size)
        .ok_or(MathError::Overflow)?;

    pool.reserved_collateral = new_reserved;
    pool.accumulated_fees = pool
        .accumulated_fees
        .checked_add(pool_fee)
        .ok_or(MathError::Overflow)?;
    pool.treasury_fees = pool
        .treasury_fees
        .checked_add(treasury_fee)
        .ok_or(MathError::Overflow)?;
    pool.operations_fees = pool
        .operations_fees
        .checked_add(operations_fee)
        .ok_or(MathError::Overflow)?;

    quote_authority.last_nonce = quote.nonce;

    emit!(OptionPurchased {
        buyer: ctx.accounts.buyer.key(),
        series: option_series.key(),
        position: position.key(),
        size: quote.size,
        strike: quote.strike_price,
        expiry: quote.expiry_timestamp,
        option_type: quote.option_type,
        premium_paid: quote.premium,
        timestamp: clock.unix_timestamp,
    });

    msg!("Option purchased successfully");
    msg!("Position: {}", position.key());
    msg!("PowerOption Token minted: {}", quote.size);

    Ok(())
}

#[derive(Accounts)]
#[instruction(quote: OffchainQuote)]
pub struct TestVerifyQuote<'info> {
    #[account(
        mut,
        seeds = [PREFIX_QUOTE_AUTHORITY],
        bump = quote_authority.bump,
    )]
    pub quote_authority: Account<'info, QuoteAuthority>,
}

pub fn test_verify_quote(ctx: Context<TestVerifyQuote>, quote: OffchainQuote) -> Result<()> {
    let quote_authority = &ctx.accounts.quote_authority;
    quote.verify_quote_signature(&quote_authority.signer)?;

    Ok(())
}
