/// Settle (exercise) an option at expiry
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::{AccessError, LiquidityError, MathError, OptionError, TokenError};
use crate::events::OptionExcersized;
use crate::state::{OptionPosition, OptionSeries, OptionType, Pool};
use crate::utils::{calculate_call_payout, calculate_put_payout, is_expired};

#[derive(Accounts)]
pub struct ExerciseOption<'info> {
    #[account(
        mut,
        seeds = [PREFIX_POOL, pool.admin.as_ref(), pool.usdc_mint.as_ref()],
        bump = pool.bump,
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [
            PREFIX_OPTION_SERIES,
            option_series.pool.as_ref(),
            option_series.underlying_asset_mint.as_ref(),
            &option_series.strike_price.to_le_bytes(),
            &option_series.expiry_timestamp.to_le_bytes(),
            &[option_series.option_type.as_u8()],
        ],
        bump = option_series.bump,
    )]
    pub option_series: Account<'info, OptionSeries>,

    #[account(
        mut,
        seeds = [
            PREFIX_OPTION_TOKEN_MINT,
            option_series.key().as_ref(),
        ],
        bump,
    )]
    pub option_token_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [
            PREFIX_OPTION_POSITION,
            option_series.key().as_ref(),
            position.owner.as_ref(),
        ],
        bump = position.bump,
    constraint = position.owner == owner.key() @ AccessError::Unauthorized,
    constraint = !position.is_exercised @ OptionError::AlreadyExercised,
    )]
    pub position: Account<'info, OptionPosition>,

    #[account(
        mut,
        seeds = [PREFIX_POOL_VAULT, pool.key().as_ref()],
        bump,
    )]
    pub pool_vault: Account<'info, TokenAccount>,

    /// Owner's PowerOption Token (POT) account (will burn tokens)
    #[account(
        mut,
    constraint = owner_option_token.mint == option_token_mint.key() @ TokenError::InvalidMint,
        constraint = owner_option_token.owner == owner.key(),
    )]
    pub owner_option_token: Account<'info, TokenAccount>,

    /// Owner's USDC account (receives payout)
    #[account(
        mut,
    constraint = owner_usdc.mint == pool.usdc_mint @ TokenError::InvalidMint,
        constraint = owner_usdc.owner == owner.key(),
    )]
    pub owner_usdc: Account<'info, TokenAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

pub fn process(
    ctx: Context<ExerciseOption>,
    settlement_price: u128, // Spot price at settlement (scaled by PRICE_SCALE)
) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let option_series = &mut ctx.accounts.option_series;
    let position = &mut ctx.accounts.position;
    let clock = Clock::get()?;

    // 1. Check option expiry
    require!(
        is_expired(option_series.expiry_timestamp, clock.unix_timestamp),
        OptionError::NotExpired
    );

    // 2. Verify position matches series
    require!(
        position.series == option_series.key(),
        OptionError::OptionSeriesMismatch
    );

    // 3. Validate settlement price (in production, get from oracle)
    require!(settlement_price > 0, OptionError::StaleSettlementPrice);

    // === Calculate Payout ===
    let payout = match option_series.option_type {
        OptionType::Call => calculate_call_payout(
            position.order_size,
            option_series.strike_price as u128,
            settlement_price,
        )?,
        OptionType::Put => calculate_put_payout(
            position.order_size,
            option_series.strike_price as u128,
            settlement_price,
        )?,
    };

    msg!(
        "Settling {:?} option: strike={}, spot={}, payout={}",
        option_series.option_type,
        option_series.strike_price,
        settlement_price,
        payout
    );

    //  Burn owner's option tokens
    let burn_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Burn {
            mint: ctx.accounts.option_token_mint.to_account_info(),
            from: ctx.accounts.owner_option_token.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        },
    );
    token::burn(burn_ctx, position.order_size)?;

    // Transfer Payout (if in the money)
    if payout > 0 {
        // Check pool has sufficient liquidity
        require!(
            pool.total_liquidity >= payout,
            LiquidityError::InsufficientPoolLiquidity
        );

        let seeds = &[
            PREFIX_POOL,
            pool.admin.as_ref(),
            pool.usdc_mint.as_ref(),
            &[pool.bump],
        ];
        let signer_seeds = &[&seeds[..]];

        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.pool_vault.to_account_info(),
                to: ctx.accounts.owner_usdc.to_account_info(),
                authority: pool.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(transfer_ctx, payout)?;

        // Update pool liquidity
        pool.total_liquidity = pool
            .total_liquidity
            .checked_sub(payout)
            .ok_or(MathError::Underflow)?;
    }

    // Update position state
    position.is_exercised = true;
    position.exercise_timestamp = Some(clock.unix_timestamp);
    position.payout_usdc_amount = payout;

    option_series.option_token_supply = option_series
        .option_token_supply
        .checked_sub(position.order_size)
        .ok_or(MathError::Underflow)?;

    // Release reserved collateral using stored max payout estimate
    pool.release_reserved_collateral(position.max_payout_estimate)?;

    emit!(OptionExcersized {
        owner: ctx.accounts.owner.key(),
        series: option_series.key(),
        position: position.key(),
        size: position.order_size,
        payout,
        settlement_price,
        timestamp: clock.unix_timestamp,
    });

    msg!("Option settled successfully. Payout: {}", payout);

    Ok(())
}
