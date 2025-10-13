/// Complete withdrawal after cooldown period
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::{LiquidityError, MathError, TokenError};
use crate::events::WithdrawalCompleted;
use crate::state::{Pool, LiquidityProvider};

#[derive(Accounts)]
pub struct CompleteWithdrawal<'info> {
    #[account(
        mut,
        seeds = [PREFIX_POOL, pool.admin.as_ref(), pool.usdc_mint.as_ref()],
        bump = pool.bump,
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [PREFIX_LP_TOKEN_MINT, pool.key().as_ref()],
        bump,
    )]
    pub lp_mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [PREFIX_POOL_VAULT, pool.key().as_ref()],
        bump,
    )]
    pub pool_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [PREFIX_LIQUIDITY_PROVIDER, pool.key().as_ref(), provider.key().as_ref()],
        bump = provider_cooldown.bump,
    )]
    pub provider_cooldown: Account<'info, LiquidityProvider>,

    /// Provider's LP token account
    #[account(
        mut,
    constraint = provider_lp.mint == pool.lp_mint @ TokenError::InvalidMint,
        constraint = provider_lp.owner == provider.key(),
    )]
    pub provider_lp: Account<'info, TokenAccount>,

    /// Provider's USDC token account
    #[account(
        mut,
    constraint = provider_usdc.mint == pool.usdc_mint @ TokenError::InvalidMint,
        constraint = provider_usdc.owner == provider.key(),
    )]
    pub provider_usdc: Account<'info, TokenAccount>,

    #[account(mut)]
    pub provider: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

pub fn process(ctx: Context<CompleteWithdrawal>, lp_shares: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let provider_cooldown = &ctx.accounts.provider_cooldown;
    let clock = Clock::get()?;

    require!(lp_shares > 0, LiquidityError::AmountTooSmall);

    // Check cooldown has elapsed based on last deposit timestamp
    let unlock_timestamp = provider_cooldown
        .last_deposit_timestamp
        .checked_add(pool.cooldown_period)
        .ok_or(MathError::Overflow)?;

    require!(
        clock.unix_timestamp >= unlock_timestamp,
        LiquidityError::CooldownNotElapsed
    );

    // Check provider has sufficient LP shares
    require!(
        ctx.accounts.provider_lp.amount >= lp_shares,
        LiquidityError::InsufficientLPShares
    );

    // Calculate USDC amount to return
    let usdc_amount = pool.calculate_withdrawal_amount(lp_shares)?;

    // Check pool has sufficient liquidity (not all reserved)
    let available = pool.available_liquidity()?;
    require!(
        usdc_amount <= available,
        LiquidityError::InsufficientPoolLiquidity
    );

    msg!(
        "Burning {} LP shares, returning {} USDC",
        lp_shares,
        usdc_amount
    );

    // Burn LP tokens
    let burn_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Burn {
            mint: ctx.accounts.lp_mint.to_account_info(),
            from: ctx.accounts.provider_lp.to_account_info(),
            authority: ctx.accounts.provider.to_account_info(),
        },
    );
    token::burn(burn_ctx, lp_shares)?;

    // Transfer USDC from pool vault to provider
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
            to: ctx.accounts.provider_usdc.to_account_info(),
            authority: pool.to_account_info(),
        },
        signer_seeds,
    );
    token::transfer(transfer_ctx, usdc_amount)?;

    // Update pool state
    pool.total_liquidity = pool
        .total_liquidity
        .checked_sub(usdc_amount)
        .ok_or(MathError::Underflow)?;

    pool.total_lp_shares = pool
        .total_lp_shares
        .checked_sub(lp_shares)
        .ok_or(MathError::Underflow)?;

    emit!(WithdrawalCompleted {
        provider: ctx.accounts.provider.key(),
        pool: pool.key(),
        lp_shares_burned: lp_shares,
        usdc_amount,
        timestamp: clock.unix_timestamp,
    });

    msg!("Withdrawal completed successfully");

    Ok(())
}
