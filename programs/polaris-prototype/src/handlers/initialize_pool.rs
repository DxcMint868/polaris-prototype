/// Initialize a new liquidity pool
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::*;
use crate::events::PoolInitialized;
use crate::state::{Pool, QuoteAuthority};

#[derive(Accounts)]
pub struct InitializePool<'info> {
    #[account(
        init,
        payer = admin,
        space = Pool::INIT_SPACE,
        seeds = [PREFIX_POOL, admin.key().as_ref(), usdc_mint.key().as_ref()],
        bump
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        init,
        payer = admin,
        seeds = [PREFIX_LP_TOKEN_MINT, pool.key().as_ref()],
        bump,
        mint::decimals = 6,
        mint::authority = pool,
    )]
    pub lp_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        seeds = [PREFIX_POOL_VAULT, pool.key().as_ref()],
        bump,
        token::mint = usdc_mint,
        token::authority = pool,
    )]
    pub pool_vault: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = admin,
        space = QuoteAuthority::INIT_SPACE,
        seeds = [PREFIX_QUOTE_AUTHORITY],
        bump
    )]
    pub quote_authority: Account<'info, QuoteAuthority>,

    /// USDC mint
    pub usdc_mint: Account<'info, Mint>,

    /// Treasury wallet for fee collection
    /// CHECK: Can be any account to receive fees
    pub treasury: UncheckedAccount<'info>,

    /// Operations wallet for fee collection
    /// CHECK: Can be any account to receive fees
    pub operations: UncheckedAccount<'info>,

    /// Off-chain quote signer public key
    /// CHECK: Just storing the pubkey for signature verification
    pub quote_signer: UncheckedAccount<'info>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<InitializePool>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let quote_authority = &mut ctx.accounts.quote_authority;
    let clock = Clock::get()?;

    // Initialize pool
    pool.admin = ctx.accounts.admin.key();
    pool.usdc_mint = ctx.accounts.usdc_mint.key();
    pool.vault = ctx.accounts.pool_vault.key();
    pool.lp_mint = ctx.accounts.lp_mint.key();
    pool.total_liquidity = 0;
    pool.total_lp_shares = 0;
    pool.reserved_collateral = 0;
    pool.accumulated_fees = 0;
    pool.treasury_fees = 0;
    pool.operations_fees = 0;
    pool.treasury = ctx.accounts.treasury.key();
    pool.operations = ctx.accounts.operations.key();
    pool.cooldown_period = WITHDRAWAL_COOLDOWN_SECONDS;
    pool.paused = false;
    pool.bump = ctx.bumps.pool;
    pool.reserved = [0; 64];

    // Initialize quote authority
    quote_authority.admin = ctx.accounts.admin.key();
    quote_authority.signer = ctx.accounts.quote_signer.key();
    quote_authority.last_nonce = 0;
    quote_authority.bump = ctx.bumps.quote_authority;
    quote_authority.reserved = [0; 64];

    emit!(PoolInitialized {
        pool: pool.key(),
        admin: pool.admin,
        usdc_mint: pool.usdc_mint,
        lp_mint: pool.lp_mint,
        vault: pool.vault,
        timestamp: clock.unix_timestamp,
    });

    msg!("Pool initialized: {}", pool.key());
    msg!("LP mint: {}", pool.lp_mint);
    msg!("Vault: {}", pool.vault);
    msg!("Quote authority: {}", quote_authority.key());

    Ok(())
}
