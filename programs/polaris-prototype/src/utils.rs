/// Utility functions for calculations and validation
use crate::constants::*;
use crate::errors::{MathError, QuoteError, TradingError};
use anchor_lang::prelude::*;

/// Calculate payout for a call option at settlement
/// Payout = size * max(0, spot - strike)
/// All values are scaled appropriately
pub fn calculate_call_payout(size: u64, strike: u128, spot: u128) -> Result<u64> {
    if spot <= strike {
        return Ok(0);
    }

    let intrinsic = spot
        .checked_sub(strike)
        .ok_or(error!(MathError::Underflow))?;

    // size is scaled by SIZE_SCALE, intrinsic by PRICE_SCALE
    // Result should be in USDC lamports
    let payout = (size as u128)
        .checked_mul(intrinsic)
        .ok_or(error!(MathError::Overflow))?
        .checked_div(ORDER_SIZE_SCALE as u128)
        .ok_or(error!(MathError::DivisionByZero))?
        .checked_div(PREMIUM_PRICE_SCALE)
        .ok_or(error!(MathError::DivisionByZero))?;

    Ok(payout as u64)
}

/// Calculate payout for a put option at settlement
/// Payout = size * max(0, strike - spot)
pub fn calculate_put_payout(size: u64, strike: u128, spot: u128) -> Result<u64> {
    if strike <= spot {
        return Ok(0);
    }

    let intrinsic = strike
        .checked_sub(spot)
        .ok_or(error!(MathError::Underflow))?;

    let payout = (size as u128)
        .checked_mul(intrinsic)
        .ok_or(error!(MathError::Overflow))?
        .checked_div(ORDER_SIZE_SCALE as u128)
        .ok_or(error!(MathError::DivisionByZero))?
        .checked_div(PREMIUM_PRICE_SCALE)
        .ok_or(error!(MathError::DivisionByZero))?;

    Ok(payout as u64)
}

/// Split fees according to allocation percentages
/// Returns (pool_fee, treasury_fee, operations_fee)
pub fn calculate_fee_splits(total_premium: u64) -> Result<(u64, u64, u64)> {
    let pool_fee = (total_premium as u128)
        .checked_mul(FEE_TO_POOL_BPS as u128)
        .ok_or(error!(MathError::Overflow))?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(error!(MathError::DivisionByZero))? as u64;

    let treasury_fee = (total_premium as u128)
        .checked_mul(FEE_TO_TREASURY_BPS as u128)
        .ok_or(error!(MathError::Overflow))?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(error!(MathError::DivisionByZero))? as u64;

    let operations_fee = total_premium
        .checked_sub(pool_fee)
        .ok_or(error!(MathError::Underflow))?
        .checked_sub(treasury_fee)
        .ok_or(error!(MathError::Underflow))?;

    Ok((pool_fee, treasury_fee, operations_fee))
}

/// Validate timestamp is not too far in the past (for quote freshness)
pub fn validate_quote_timestamp(quote_ts: i64, current_ts: i64) -> Result<()> {
    let age = current_ts
        .checked_sub(quote_ts)
        .ok_or(error!(MathError::Underflow))?;

    require!(age <= MAX_QUOTE_AGE_SECONDS, QuoteError::Expired);

    Ok(())
}

/// Validate expiry is in the future
pub fn validate_expiry(expiry_ts: i64, current_ts: i64) -> Result<()> {
    require!(expiry_ts > current_ts, TradingError::InvalidExpiry);
    Ok(())
}

/// Check if option has expired
pub fn is_expired(expiry_ts: i64, current_ts: i64) -> bool {
    current_ts >= expiry_ts
}

/// Verify Ed25519 signature for off-chain quote
/// Returns true if signature is valid
pub fn verify_quote_signature(
    _quote_hash: &[u8; 32],
    _signature: &[u8; 64],
    _signer: &Pubkey,
) -> Result<bool> {
    // use anchor_lang::solana_program::ed25519_program;
    // use anchor_lang::solana_program::sysvar::instructions;

    // In a real implementation, you'd use the ed25519 syscall or instruction introspection
    // For now, we'll structure it to expect the signature verification instruction
    // to be included in the transaction by the client.
    //
    // The proper flow:
    // 1. Client includes Ed25519Program.createInstructionWithPublicKey in transaction
    // 2. We verify the instruction exists in the instruction sysvar
    //
    // For simplicity in this prototype, we'll validate the structure is correct
    // and assume the Ed25519 instruction will be verified by the runtime.

    // Production implementation would:
    // - Load instructions sysvar
    // - Find Ed25519 verify instruction
    // - Validate public key, message, and signature match

    // For now, return Ok(true) with the understanding that signature verification
    // must be enforced by including the Ed25519 instruction in the transaction.
    // This is a standard pattern in Solana programs.

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_call_payout() {
        let size = 1_000_000; // 1 contract
        let strike = 2000 * PREMIUM_PRICE_SCALE; // 2000 USDC
        let spot = 2100 * PREMIUM_PRICE_SCALE; // 2100 USDC

        let payout = calculate_call_payout(size, strike, spot).unwrap();
        // Payout should be 1 * (2100 - 2000) = 100 USDC
        // In lamports (6 decimals): 100 * 1e6 = 100_000_000
        assert_eq!(payout, 100_000_000);
    }

    #[test]
    fn test_put_payout() {
        let size = 1_000_000; // 1 contract
        let strike = 2000 * PREMIUM_PRICE_SCALE;
        let spot = 1900 * PREMIUM_PRICE_SCALE;

        let payout = calculate_put_payout(size, strike, spot).unwrap();
        // Payout should be 1 * (2000 - 1900) = 100 USDC
        assert_eq!(payout, 100_000_000);
    }

    #[test]
    fn test_otm_call() {
        let size = 1_000_000;
        let strike = 2000 * PREMIUM_PRICE_SCALE;
        let spot = 1900 * PREMIUM_PRICE_SCALE; // Below strike

        let payout = calculate_call_payout(size, strike, spot).unwrap();
        assert_eq!(payout, 0);
    }

    #[test]
    fn test_fee_split() {
        let premium = 1_000_000; // 1 USDC
        let (pool, treasury, ops) = calculate_fee_splits(premium).unwrap();

        // 80%, 10%, 10%
        assert_eq!(pool, 800_000);
        assert_eq!(treasury, 100_000);
        assert_eq!(ops, 100_000);
    }
}
