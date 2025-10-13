use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::{LiquidityError, MathError, TokenError};
use crate::events::LiquidityAdded;
use crate::state::{LiquidityProvider, Pool};

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    #[account(
        mut,
        seeds = [PREFIX_POOL, pool.admin.as_ref(), pool.usdc_mint.as_ref()],
        bump = pool.bump,
    constraint = !pool.paused @ LiquidityError::PoolPaused,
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
    constraint = pool_vault.mint == pool.usdc_mint @ TokenError::InvalidMint,
    )]
    pub pool_vault: Account<'info, TokenAccount>,

    /// Provider's USDC token account
    #[account(
        mut,
    constraint = provider_usdc.mint == pool.usdc_mint @ TokenError::InvalidMint,
        constraint = provider_usdc.owner == provider.key(),
    )]
    pub provider_usdc: Account<'info, TokenAccount>,

    /// Provider's LP token account (will receive PLT)
    #[account(
        mut,
    constraint = provider_lp.mint == pool.lp_mint @ TokenError::InvalidMint,
        constraint = provider_lp.owner == provider.key(),
    )]
    pub provider_lp: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = provider,
        space = LiquidityProvider::INIT_SPACE,
        seeds = [PREFIX_LIQUIDITY_PROVIDER, pool.key().as_ref(), provider.key().as_ref()],
        bump,
    )]
    pub liquidity_provider: Account<'info, LiquidityProvider>,

    #[account(mut)]
    pub provider: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn process(ctx: Context<AddLiquidity>, amount: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let clock = Clock::get()?;

    require!(amount > 0, LiquidityError::AmountTooSmall);

    // Calc LP shares then mint
    let lp_shares = pool.calculate_lp_shares(amount)?;

    msg!(
        "Depositing {} USDC, minting {} LP shares",
        amount,
        lp_shares
    );

    // Transfer USDC from provider to pool vault
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Transfer {
            from: ctx.accounts.provider_usdc.to_account_info(),
            to: ctx.accounts.pool_vault.to_account_info(),
            authority: ctx.accounts.provider.to_account_info(),
        },
    );
    token::transfer(transfer_ctx, amount)?;

    // Mint LP tokens to provider
    let pool_key = pool.key();
    let seeds = &[
        PREFIX_LP_TOKEN_MINT,
        pool_key.as_ref(),
        &[ctx.bumps.lp_mint],
    ];
    let signer_seeds = &[&seeds[..]];

    let mint_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        MintTo {
            mint: ctx.accounts.lp_mint.to_account_info(),
            to: ctx.accounts.provider_lp.to_account_info(),
            authority: pool.to_account_info(),
        },
        signer_seeds,
    );
    token::mint_to(mint_ctx, lp_shares)?;

    // Update pool state
    pool.total_liquidity = pool
        .total_liquidity
        .checked_add(amount)
        .ok_or(MathError::Overflow)?;

    pool.total_lp_shares = pool
        .total_lp_shares
        .checked_add(lp_shares)
        .ok_or(MathError::Overflow)?;

    let provider_cooldown = &mut ctx.accounts.liquidity_provider;
    provider_cooldown.provider = ctx.accounts.provider.key();
    provider_cooldown.pool = pool.key();
    provider_cooldown.last_deposit_timestamp = clock.unix_timestamp;
    provider_cooldown.bump = ctx.bumps.liquidity_provider;
    if provider_cooldown.reserved != [0; 64] {
        provider_cooldown.reserved = [0; 64];
    }

    emit!(LiquidityAdded {
        provider: ctx.accounts.provider.key(),
        pool: pool.key(),
        usdc_amount: amount,
        lp_shares_minted: lp_shares,
        timestamp: clock.unix_timestamp,
    });

    msg!("Liquidity added successfully");

    Ok(())
}
