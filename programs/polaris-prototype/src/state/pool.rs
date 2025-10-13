use crate::errors::MathError;
use anchor_lang::prelude::*;

/// Pool: central liquidity vault where LPs stake USDC to underwrite options.
/// PDA seeds: [b"pool", admin.key(), usdc_mint.key()]
#[account]
#[derive(Debug)]
pub struct Pool {
    /// Admin/owner of the pool
    pub admin: Pubkey,

    /// USDC mint (quote currency for all options)
    pub usdc_mint: Pubkey,

    /// Pool's USDC vault (PDA token account)
    pub vault: Pubkey,

    /// LP token mint (PowerLP Token = PLT)
    pub lp_mint: Pubkey,

    /// Total liquidity deposited (USDC, in lamports with 6 decimals typically)
    pub total_liquidity: u64,

    /// Total LP shares minted (PLT supply)
    pub total_lp_shares: u64,

    /// Total collateral reserved for outstanding options (in USDC amount)
    /// This tracks how much of total_liquidity is locked for potential payouts
    pub reserved_collateral: u128,

    /// Accumulated fees in pool (80% of premiums)
    pub accumulated_fees: u64,

    /// Treasury accumulated fees (10% of premiums)
    pub treasury_fees: u64,

    /// Operations accumulated fees (10% of premiums)
    pub operations_fees: u64,

    /// Treasury wallet
    pub treasury: Pubkey,

    /// Operations wallet
    pub operations: Pubkey,

    /// Cooldown period for withdrawals (seconds, default 7 days)
    pub cooldown_period: i64,

    /// Whether pool is paused (emergency stop)
    pub paused: bool,

    /// PDA bump
    pub bump: u8,

    /// Reserved for future fields
    pub reserved: [u8; 64],
}

impl Pool {
    /// Available liquidity = total - reserved
    pub fn available_liquidity(&self) -> Result<u64> {
        self.total_liquidity
            .checked_sub(self.reserved_collateral as u64)
            .ok_or(error!(MathError::Underflow))
    }

    /// Calculate LP shares to mint for a given USDC deposit
    /// shares = (deposit * total_lp_shares) / total_liquidity
    /// If first deposit, mint 1:1 with deposit amount
    pub fn calculate_lp_shares(&self, deposit_amount: u64) -> Result<u64> {
        if self.total_lp_shares == 0 || self.total_liquidity == 0 {
            // First deposit: 1:1 ratio
            Ok(deposit_amount)
        } else {
            // Pro-rata based on existing pool
            let shares = (deposit_amount as u128)
                .checked_mul(self.total_lp_shares as u128)
                .ok_or(error!(MathError::Overflow))?
                .checked_div(self.total_liquidity as u128)
                .ok_or(error!(MathError::DivisionByZero))?;

            Ok(shares as u64)
        }
    }

    /// Calculate USDC amount for a given LP share burn
    /// usdc = (shares * total_liquidity) / total_lp_shares
    pub fn calculate_withdrawal_amount(&self, lp_shares: u64) -> Result<u64> {
        if self.total_lp_shares == 0 {
            return Err(error!(MathError::DivisionByZero));
        }

        let amount = (lp_shares as u128)
            .checked_mul(self.total_liquidity as u128)
            .ok_or(error!(MathError::Overflow))?
            .checked_div(self.total_lp_shares as u128)
            .ok_or(error!(MathError::DivisionByZero))?;

        Ok(amount as u64)
    }

    pub fn release_reserved_collateral(&mut self, amount: u64) -> Result<()> {
        self.reserved_collateral = self.reserved_collateral.saturating_sub(amount as u128);
        Ok(())
    }
}

impl anchor_lang::prelude::Space for Pool {
    /// 8 (discriminator) + 32 (admin) + 32 (usdc_mint) + 32 (vault) + 32 (lp_mint)
    /// + 8 (total_liquidity) + 8 (total_lp_shares) + 16 (reserved_collateral)
    /// + 8 (accumulated_fees) + 8 (treasury_fees) + 8 (operations_fees)
    /// + 32 (treasury) + 32 (operations) + 8 (cooldown_period) + 1 (paused)
    /// + 1 (bump) + 64 (reserved)
    /// = 8 + 160 + 48 + 80 + 8 + 1 + 1 + 64 = 370
    const INIT_SPACE: usize = (
        8   // anchor discriminator
            + 32 // admin (Pubkey)
            + 32 // usdc_mint (Pubkey)
            + 32 // vault (Pubkey)
            + 32 // lp_mint (Pubkey)
            + 8  // total_liquidity (u64)
            + 8  // total_lp_shares (u64)
            + 16 // reserved_collateral (u128)
            + 8  // accumulated_fees (u64)
            + 8  // treasury_fees (u64)
            + 8  // operations_fees (u64)
            + 32 // treasury (Pubkey)
            + 32 // operations (Pubkey)
            + 8  // cooldown_period (i64)
            + 1  // paused (bool)
            + 1  // bump (u8)
            + 64
        // reserved ([u8;64])
    );
}
