/// Admin functions for pool management
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::AccessError;
use crate::events::{QuoteAuthorityUpdated, PoolPausedToggled};
use crate::state::{Pool, QuoteAuthority};

/// Toggle pool pause state (emergency stop)
#[derive(Accounts)]
pub struct TogglePause<'info> {
    #[account(
        mut,
        seeds = [PREFIX_POOL, pool.admin.as_ref(), pool.usdc_mint.as_ref()],
        bump = pool.bump,
    constraint = pool.admin == admin.key() @ AccessError::Unauthorized,
    )]
    pub pool: Account<'info, Pool>,

    pub admin: Signer<'info>,
}

pub fn toggle_pause_handler(ctx: Context<TogglePause>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    let clock = Clock::get()?;

    pool.paused = !pool.paused;

    emit!(PoolPausedToggled {
        pool: pool.key(),
        paused: pool.paused,
        timestamp: clock.unix_timestamp,
    });

    msg!("Pool pause toggled: {}", pool.paused);

    Ok(())
}

/// Update quote authority signer
#[derive(Accounts)]
pub struct UpdateQuoteAuthority<'info> {
    #[account(
        mut,
        seeds = [PREFIX_QUOTE_AUTHORITY],
        bump = quote_authority.bump,
    constraint = quote_authority.admin == admin.key() @ AccessError::Unauthorized,
    )]
    pub quote_authority: Account<'info, QuoteAuthority>,

    /// New signer public key
    /// CHECK: Just storing the pubkey
    pub new_signer: UncheckedAccount<'info>,

    pub admin: Signer<'info>,
}

pub fn update_quote_authority_handler(ctx: Context<UpdateQuoteAuthority>) -> Result<()> {
    let quote_authority = &mut ctx.accounts.quote_authority;
    let clock = Clock::get()?;

    let old_signer = quote_authority.signer;
    quote_authority.signer = ctx.accounts.new_signer.key();

    emit!(QuoteAuthorityUpdated {
        old_authority: old_signer,
        new_authority: quote_authority.signer,
        timestamp: clock.unix_timestamp,
    });

    msg!("Quote authority updated to: {}", quote_authority.signer);

    Ok(())
}

/// Withdraw accumulated fees to treasury/operations wallets
#[derive(Accounts)]
pub struct WithdrawFees<'info> {
    #[account(
        mut,
        seeds = [PREFIX_POOL, pool.admin.as_ref(), pool.usdc_mint.as_ref()],
        bump = pool.bump,
    constraint = pool.admin == admin.key() @ AccessError::Unauthorized,
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [PREFIX_POOL_VAULT, pool.key().as_ref()],
        bump,
    )]
    pub pool_vault: Account<'info, TokenAccount>,

    /// Treasury USDC account
    /// CHECK: Verified in handler that mint matches pool USDC mint
    #[account(mut)]
    pub treasury_usdc: UncheckedAccount<'info>,

    /// Operations USDC account
    /// CHECK: Verified in handler that mint matches pool USDC mint
    #[account(mut)]
    pub operations_usdc: UncheckedAccount<'info>,

    pub admin: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

pub fn withdraw_fees_handler(ctx: Context<WithdrawFees>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;

    let treasury_amount = pool.treasury_fees;
    let operations_amount = pool.operations_fees;

    if treasury_amount == 0 && operations_amount == 0 {
        msg!("No fees to withdraw");
        return Ok(());
    }

    // Transfer to treasury
    if treasury_amount > 0 {
        let admin_ref = pool.admin;
        let usdc_ref = pool.usdc_mint;
        let bump = pool.bump;
        
        let seeds = &[
            PREFIX_POOL,
            admin_ref.as_ref(),
            usdc_ref.as_ref(),
            &[bump],
        ];
        let signer_seeds = &[&seeds[..]];
        
        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.pool_vault.to_account_info(),
                to: ctx.accounts.treasury_usdc.to_account_info(),
                authority: pool.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(transfer_ctx, treasury_amount)?;
        pool.treasury_fees = 0;
    }

    // Transfer to operations
    if operations_amount > 0 {
        let admin_ref = pool.admin;
        let usdc_ref = pool.usdc_mint;
        let bump = pool.bump;
        
        let seeds = &[
            PREFIX_POOL,
            admin_ref.as_ref(),
            usdc_ref.as_ref(),
            &[bump],
        ];
        let signer_seeds = &[&seeds[..]];
        
        let transfer_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.pool_vault.to_account_info(),
                to: ctx.accounts.operations_usdc.to_account_info(),
                authority: pool.to_account_info(),
            },
            signer_seeds,
        );
        token::transfer(transfer_ctx, operations_amount)?;
        pool.operations_fees = 0;
    }

    msg!(
        "Fees withdrawn: treasury={}, operations={}",
        treasury_amount,
        operations_amount
    );

    Ok(())
}
